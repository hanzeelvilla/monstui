use ratatui::{
    Frame,
    crossterm::event::{Event, KeyCode},
    layout::{Constraint, Layout, Rect},
    style::{Color, Style, Stylize},
    text::Line,
    widgets::{Block, BorderType, Clear, Paragraph},
};
use rusqlite::Connection;
use tui_input::{Input, backend::crossterm::EventHandler};

use crate::{
    cli::{parse_datetime, parse_price},
    db,
};

const LABELS: [&str; 3] = ["Flavor", "Price", "At"];
const FLAVOR: usize = 0;
const PRICE: usize = 1;
const AT: usize = 2;
const LABEL_WIDTH: u16 = 9;

pub enum Outcome {
    Editing,
    Cancelled,
    /// Holds the ID of the saved entry
    Saved(i64),
}

pub struct Form {
    /// `None` when adding a new can
    entry_id: Option<i64>,
    flavors: Vec<db::Flavor>,
    /// Index of the chosen flavor in `flavors`
    flavor: usize,
    price: Input,
    at: Input,
    focus: usize,
    error: Option<String>,
}

impl Form {
    pub fn add(conn: &Connection) -> color_eyre::Result<Self> {
        Ok(Self {
            entry_id: None,
            flavors: db::list_flavors(conn)?,
            flavor: 0,
            price: Input::default(),
            at: Input::default(),
            focus: FLAVOR,
            error: None,
        })
    }

    pub fn edit(conn: &Connection, entry: &db::Entry) -> color_eyre::Result<Self> {
        let flavors = db::list_flavors(conn)?;
        let flavor = flavors
            .iter()
            .position(|f| f.name == entry.flavor)
            .unwrap_or_default();

        Ok(Self {
            entry_id: Some(entry.id),
            flavors,
            flavor,
            price: Input::new(entry.price.to_string()),
            at: Input::new(db::format_datetime(entry.drunk_at)?),
            focus: FLAVOR,
            error: None,
        })
    }

    pub fn handle_event(&mut self, event: &Event, conn: &Connection) -> Outcome {
        let Some(key) = event.as_key_press_event() else {
            return Outcome::Editing;
        };

        match key.code {
            KeyCode::Esc => return Outcome::Cancelled,
            KeyCode::Enter => match self.save(conn) {
                Ok(id) => return Outcome::Saved(id),
                Err(error) => self.error = Some(error),
            },
            KeyCode::Tab | KeyCode::Down => self.focus = (self.focus + 1) % LABELS.len(),
            KeyCode::BackTab | KeyCode::Up => {
                self.focus = (self.focus + LABELS.len() - 1) % LABELS.len();
            }
            KeyCode::Left if self.focus == FLAVOR => self.select_flavor(-1),
            KeyCode::Right if self.focus == FLAVOR => self.select_flavor(1),
            _ => {
                let input = match self.focus {
                    PRICE => &mut self.price,
                    AT => &mut self.at,
                    _ => return Outcome::Editing,
                };
                input.handle_event(event);
                self.error = None;
            }
        }

        Outcome::Editing
    }

    /// Moves the flavor selection, wrapping around the catalog
    fn select_flavor(&mut self, step: isize) {
        let count = self.flavors.len() as isize;
        if count > 0 {
            self.flavor = (self.flavor as isize + step).rem_euclid(count) as usize;
            self.error = None;
        }
    }

    fn save(&self, conn: &Connection) -> Result<i64, String> {
        let flavor = self
            .flavors
            .get(self.flavor)
            .ok_or("The catalog is empty, add a flavor first")?;
        let price = parse_price(self.price.value().trim())?;
        let at = self.at.value().trim();
        let drunk_at = if at.is_empty() {
            db::now().map_err(|e| e.to_string())?
        } else {
            parse_datetime(at).map_err(|_| "Date must be YYYY-MM-DD HH:MM".to_string())?
        };

        let saved =
            match self.entry_id {
                Some(id) => db::edit_entry(conn, id, Some(flavor.id), Some(price), Some(drunk_at))
                    .map(|()| id),
                None => db::add_entry(conn, flavor.id, price, drunk_at)
                    .map(|()| conn.last_insert_rowid()),
            };

        saved.map_err(|e| e.to_string())
    }

    pub fn render(&self, frame: &mut Frame, accent: Color) {
        let area = frame
            .area()
            .centered(Constraint::Length(50), Constraint::Length(7));
        let title = if self.entry_id.is_some() {
            " Edit can "
        } else {
            " Add can "
        };
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .title(title)
            .title_bottom(" ←/→ flavor  Tab next  Enter save  Esc cancel ")
            .border_style(Style::new().fg(accent));
        let inner = block.inner(area);

        frame.render_widget(Clear, area);
        frame.render_widget(block, area);

        // Three fields, a spacer and the error message
        let rows: [Rect; 5] = Layout::vertical([Constraint::Length(1); 5]).areas(inner);

        for (index, label) in LABELS.iter().enumerate() {
            let [label_area, value_area] =
                Layout::horizontal([Constraint::Length(LABEL_WIDTH), Constraint::Fill(1)])
                    .areas(rows[index]);
            let focused = index == self.focus;

            let label = Line::from(format!(" {label}"));
            frame.render_widget(if focused { label.bold() } else { label }, label_area);

            match index {
                FLAVOR => self.render_flavor(frame, value_area),
                PRICE => render_input(frame, value_area, &self.price, "", focused),
                _ => render_input(frame, value_area, &self.at, "(now)", focused),
            }
        }

        if let Some(error) = &self.error {
            let error = Paragraph::new(format!(" {error}")).style(Style::new().fg(Color::Red));
            frame.render_widget(error, rows[4]);
        }
    }

    fn render_flavor(&self, frame: &mut Frame, area: Rect) {
        let value = match self.flavors.get(self.flavor) {
            Some(flavor) => Line::from(format!("< {} >", flavor.name)),
            None => Line::from("(no flavors yet)").dark_gray(),
        };
        let value = if self.focus == FLAVOR {
            value.reversed()
        } else {
            value
        };
        frame.render_widget(value, area);
    }
}

fn render_input(frame: &mut Frame, area: Rect, input: &Input, placeholder: &str, focused: bool) {
    // Keep one column free for the cursor
    let width = area.width.saturating_sub(1) as usize;
    let scroll = input.visual_scroll(width);
    let value = if input.value().is_empty() {
        Paragraph::new(placeholder).dark_gray()
    } else {
        Paragraph::new(input.value()).scroll((0, scroll as u16))
    };
    frame.render_widget(value, area);

    if focused {
        let cursor = input.visual_cursor().saturating_sub(scroll) as u16;
        frame.set_cursor_position((area.x + cursor, area.y));
    }
}
