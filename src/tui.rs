mod form;

use ratatui::{
    DefaultTerminal, Frame,
    crossterm::event::{self, KeyCode},
    layout::{Alignment, Constraint},
    style::Stylize,
    text::Line,
    widgets::{Block, Clear, Paragraph, Row, Table, TableState},
};
use rusqlite::Connection;

use crate::db;
use form::{Form, Outcome};

struct App<'a> {
    conn: &'a Connection,
    entries: Vec<db::Entry>,
    table: TableState,
    /// Open popup, if any
    form: Option<Form>,
    /// ID of the entry waiting for delete confirmation
    pending_delete: Option<i64>,
    should_quit: bool,
}

impl<'a> App<'a> {
    fn new(conn: &'a Connection) -> color_eyre::Result<Self> {
        Ok(Self {
            conn,
            entries: db::list_entries(conn)?,
            table: TableState::default().with_selected(0),
            form: None,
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
        self.render_history(frame);

        if let Some(form) = &self.form {
            form.render(frame);
        }

        if let Some(entry) = self
            .pending_delete
            .and_then(|id| self.entries.iter().find(|e| e.id == id))
        {
            render_delete_confirmation(frame, entry);
        }
    }

    fn render_history(&mut self, frame: &mut Frame) {
        let block = Block::bordered()
            .title(" monstui ")
            .title_bottom(" a add   e edit   d delete   q quit ");

        if self.entries.is_empty() {
            let message = Paragraph::new("No cans yet. Press a to add one.").block(block);
            frame.render_widget(message, frame.area());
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
            .row_highlight_style(ratatui::style::Style::new().reversed())
            .block(block);
        frame.render_stateful_widget(table, frame.area(), &mut self.table);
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
            KeyCode::Down | KeyCode::Char('j') => self.table.select_next(),
            KeyCode::Up | KeyCode::Char('k') => self.table.select_previous(),
            _ => {}
        }
        Ok(())
    }

    /// Deletes the entry and keeps the selection in the same row
    fn delete(&mut self, id: i64) -> color_eyre::Result<()> {
        let index = self.table.selected().unwrap_or_default();

        db::delete_entry(self.conn, id)?;
        self.pending_delete = None;
        self.entries = db::list_entries(self.conn)?;

        let last = self.entries.len().saturating_sub(1);
        self.table.select(Some(index.min(last)));
        Ok(())
    }

    /// Reloads the history and selects the given entry
    fn reload(&mut self, selected_id: i64) -> color_eyre::Result<()> {
        self.entries = db::list_entries(self.conn)?;
        let index = self.entries.iter().position(|e| e.id == selected_id);
        self.table.select(index);
        Ok(())
    }
}

fn render_delete_confirmation(frame: &mut Frame, entry: &db::Entry) {
    let area = frame
        .area()
        .centered(Constraint::Length(50), Constraint::Length(3));
    let block = Block::bordered()
        .title(" Delete can ")
        .title_bottom(" y delete  n/Esc cancel ");
    let message = Paragraph::new(format!(" Delete #{} ({})?", entry.id, entry.flavor)).block(block);

    frame.render_widget(Clear, area);
    frame.render_widget(message, area);
}

pub fn run(conn: &Connection) -> color_eyre::Result<()> {
    let mut app = App::new(conn)?;
    ratatui::run(|terminal| app.run(terminal))
}
