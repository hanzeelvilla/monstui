mod dashboard;
mod filter;
mod form;
mod stats;
mod theme;

use ratatui::{
    DefaultTerminal, Frame,
    crossterm::event::{self, KeyCode},
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Color, Style, Stylize},
    text::Line,
    widgets::{Block, BorderType, Clear, Paragraph, Row, Table, TableState, Tabs},
};
use rusqlite::Connection;

use crate::{
    config::{self, Config},
    db,
};
use filter::FilterForm;
use form::{Form, Outcome};
use theme::ThemeForm;

#[derive(Clone, Copy, PartialEq)]
enum Screen {
    Dashboard,
    History,
    Stats,
}

struct App<'a> {
    conn: &'a Connection,
    screen: Screen,
    dashboard: dashboard::Data,
    stats: stats::Data,
    config: Config,
    /// Theme color
    accent: Color,
    /// Cans matching `filter`
    entries: Vec<db::Entry>,
    filter: db::Filter,
    table: TableState,
    /// Open popup, if any
    form: Option<Form>,
    filter_form: Option<FilterForm>,
    theme_form: Option<ThemeForm>,
    /// ID of the entry waiting for delete confirmation
    pending_delete: Option<i64>,
    should_quit: bool,
}

impl<'a> App<'a> {
    fn new(conn: &'a Connection) -> color_eyre::Result<Self> {
        let config = config::load()?;

        Ok(Self {
            accent: theme::accent(conn, config.theme.as_deref())?,
            config,
            conn,
            dashboard: dashboard::Data::load(conn)?,
            stats: stats::Data::load(conn)?,
            entries: db::list_entries(conn, &db::Filter::default())?,
            filter: db::Filter::default(),
            table: TableState::default().with_selected(0),
            screen: Screen::Dashboard,
            form: None,
            filter_form: None,
            theme_form: None,
            pending_delete: None,
            should_quit: false,
        })
    }

    fn run(&mut self, terminal: &mut DefaultTerminal) -> color_eyre::Result<()> {
        while !self.should_quit {
            terminal.draw(|frame| self.render(frame))?;
            self.handle_event()?;
        }
        Ok(())
    }

    fn render(&mut self, frame: &mut Frame) {
        let [tabs_area, body] =
            Layout::vertical([Constraint::Length(1), Constraint::Fill(1)]).areas(frame.area());

        let tabs = Tabs::new(["1 Dashboard", "2 History", "3 Stats"])
            .select(self.screen as usize)
            .highlight_style(Style::new().fg(self.accent).reversed());
        frame.render_widget(tabs, tabs_area);

        match self.screen {
            Screen::Dashboard => dashboard::render(frame, body, &self.dashboard, self.accent),
            Screen::History => self.render_history(frame, body),
            Screen::Stats => stats::render(frame, body, &self.stats, self.accent),
        }

        if let Some(form) = &self.form {
            form.render(frame, self.accent);
        }

        if let Some(filter_form) = &self.filter_form {
            filter_form.render(frame, self.accent);
        }

        if let Some(theme_form) = &self.theme_form {
            theme_form.render(frame);
        }

        if let Some(entry) = self
            .pending_delete
            .and_then(|id| self.entries.iter().find(|e| e.id == id))
        {
            render_delete_confirmation(frame, entry, self.accent);
        }
    }

    fn render_history(&mut self, frame: &mut Frame, area: Rect) {
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .title(self.history_title())
            .title_bottom(" a add   e edit   d delete   f filter   t theme   q quit ")
            .border_style(Style::new().fg(self.accent));

        if self.entries.is_empty() {
            let message = if self.filter == db::Filter::default() {
                "No cans yet. Press a to add one."
            } else {
                "No cans match this filter. Press f to change it."
            };
            let message = Paragraph::new(message).block(block);
            frame.render_widget(message, area);
            return;
        }

        let rows = self.entries.iter().map(|entry| {
            Row::new([
                Line::from(entry.id.to_string()).alignment(Alignment::Right),
                Line::from(entry.flavor.as_str()),
                Line::from(format!("${:.2}", entry.price)).alignment(Alignment::Right),
                Line::from(db::format_datetime(entry.drunk_at).unwrap_or_default()),
            ])
        });
        let widths = [
            Constraint::Length(4),
            Constraint::Fill(1),
            Constraint::Length(9),
            Constraint::Length(16),
        ];
        let header = Row::new([
            Line::from("ID").alignment(Alignment::Right),
            Line::from("Flavor"),
            Line::from("Price").alignment(Alignment::Right),
            Line::from("Date"),
        ])
        .bold();

        let table = Table::new(rows, widths)
            .header(header)
            .column_spacing(2)
            .highlight_symbol("> ")
            .row_highlight_style(Style::new().fg(self.accent).reversed())
            .block(block);
        frame.render_stateful_widget(table, area, &mut self.table);
    }

    /// Names the active filter so missing cans are not a surprise
    fn history_title(&self) -> String {
        let parts = [
            Some("monstui"),
            self.filter.flavor.as_deref(),
            self.filter.month.as_deref(),
        ];
        format!(
            " {} ",
            parts.into_iter().flatten().collect::<Vec<_>>().join(" · ")
        )
    }

    fn handle_event(&mut self) -> color_eyre::Result<()> {
        let event = event::read()?;

        if let Some(form) = &mut self.form {
            match form.handle_event(&event, self.conn) {
                Outcome::Editing => {}
                Outcome::Cancelled => self.form = None,
                Outcome::Saved(id) => {
                    self.form = None;
                    self.reload(id)?;
                }
            }
            return Ok(());
        }

        if let Some(filter_form) = &mut self.filter_form {
            match filter_form.handle_event(&event) {
                filter::Outcome::Choosing => {}
                filter::Outcome::Cancelled => self.filter_form = None,
                filter::Outcome::Applied(filter) => {
                    self.filter_form = None;
                    self.apply(filter)?;
                }
            }
            return Ok(());
        }

        if let Some(theme_form) = &mut self.theme_form {
            match theme_form.handle_event(&event) {
                theme::Outcome::Choosing => {}
                theme::Outcome::Cancelled => self.theme_form = None,
                theme::Outcome::Chosen(name) => {
                    self.theme_form = None;
                    self.set_theme(name)?;
                }
            }
            return Ok(());
        }

        let Some(key) = event.as_key_press_event() else {
            return Ok(());
        };

        // While confirming, no other key reaches the history
        if let Some(id) = self.pending_delete {
            match key.code {
                KeyCode::Char('y') => self.delete(id)?,
                KeyCode::Char('n') | KeyCode::Esc => self.pending_delete = None,
                _ => {}
            }
            return Ok(());
        }

        match key.code {
            KeyCode::Char('q') => self.should_quit = true,
            KeyCode::Char('a') => self.form = Some(Form::add(self.conn)?),
            KeyCode::Char('1') => self.screen = Screen::Dashboard,
            KeyCode::Char('2') => self.screen = Screen::History,
            KeyCode::Char('3') => self.screen = Screen::Stats,
            KeyCode::Char('t') => {
                let active = self.config.theme.as_deref();
                self.theme_form = Some(ThemeForm::new(self.conn, active)?);
            }
            // The keys below act on the history table, so it must be visible
            _ if self.screen != Screen::History => {}
            KeyCode::Char('e') => {
                let selected = self.table.selected().and_then(|i| self.entries.get(i));
                if let Some(entry) = selected {
                    self.form = Some(Form::edit(self.conn, entry)?);
                }
            }
            KeyCode::Char('d') => {
                let selected = self.table.selected().and_then(|i| self.entries.get(i));
                self.pending_delete = selected.map(|entry| entry.id);
            }
            KeyCode::Char('f') => {
                self.filter_form = Some(FilterForm::new(self.conn, &self.filter)?);
            }
            KeyCode::Down | KeyCode::Char('j') => self.table.select_next(),
            KeyCode::Up | KeyCode::Char('k') => self.table.select_previous(),
            _ => {}
        }
        Ok(())
    }

    fn set_theme(&mut self, name: Option<String>) -> color_eyre::Result<()> {
        self.accent = theme::accent(self.conn, name.as_deref())?;
        self.config.theme = name;
        config::save(&self.config)
    }

    /// Deletes the entry and keeps the selection in the same row
    fn delete(&mut self, id: i64) -> color_eyre::Result<()> {
        let index = self.table.selected().unwrap_or_default();

        db::delete_entry(self.conn, id)?;
        self.pending_delete = None;
        self.entries = db::list_entries(self.conn, &self.filter)?;

        let last = self.entries.len().saturating_sub(1);
        self.table.select(Some(index.min(last)));
        self.refresh_screens()?;
        Ok(())
    }

    fn apply(&mut self, filter: db::Filter) -> color_eyre::Result<()> {
        self.entries = db::list_entries(self.conn, &filter)?;
        self.filter = filter;
        self.table = TableState::default().with_selected(0);
        Ok(())
    }

    /// Reloads the history and selects the given entry, or the first one if
    /// the filter hides it
    fn reload(&mut self, selected_id: i64) -> color_eyre::Result<()> {
        self.entries = db::list_entries(self.conn, &self.filter)?;
        let index = self.entries.iter().position(|e| e.id == selected_id);
        self.table.select(index.or(Some(0)));
        self.refresh_screens()
    }

    fn refresh_screens(&mut self) -> color_eyre::Result<()> {
        self.dashboard = dashboard::Data::load(self.conn)?;
        self.stats = stats::Data::load(self.conn)?;
        Ok(())
    }
}

fn render_delete_confirmation(frame: &mut Frame, entry: &db::Entry, accent: Color) {
    let area = frame
        .area()
        .centered(Constraint::Length(50), Constraint::Length(3));
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .title(" Delete can ")
        .title_bottom(" y delete  n/Esc cancel ")
        .border_style(Style::new().fg(accent));
    let message = Paragraph::new(format!(" Delete #{} ({})?", entry.id, entry.flavor)).block(block);

    frame.render_widget(Clear, area);
    frame.render_widget(message, area);
}

pub fn run(conn: &Connection) -> color_eyre::Result<()> {
    let mut app = App::new(conn)?;
    ratatui::run(|terminal| app.run(terminal))
}
