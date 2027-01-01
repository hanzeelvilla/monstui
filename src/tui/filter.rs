use ratatui::{
    Frame,
    crossterm::event::{Event, KeyCode},
    layout::{Constraint, Layout, Rect},
    style::{Color, Style, Stylize},
    text::Line,
    widgets::{Block, BorderType, Clear},
};
use rusqlite::Connection;

use crate::db;

const LABELS: [&str; 2] = ["Flavor", "Month"];
const FLAVOR: usize = 0;
const LABEL_WIDTH: u16 = 9;

pub enum Outcome {
    Choosing,
    Cancelled,
    Applied(db::Filter),
}

pub struct FilterForm {
    flavors: Vec<String>,
    months: Vec<String>,
    /// Index in `flavors`, `None` means all
    flavor: Option<usize>,
    /// Index in `months`, `None` means all
    month: Option<usize>,
    focus: usize,
}

impl FilterForm {
    /// Opens the popup showing the active filter
    pub fn new(conn: &Connection, active: &db::Filter) -> color_eyre::Result<Self> {
        let flavors: Vec<String> = db::list_flavors(conn)?
            .into_iter()
            .map(|f| f.name)
            .collect();
        let mut months = db::list_months(conn)?;

        // Keep the active month selectable even if its last can was deleted
        if let Some(month) = &active.month
            && !months.contains(month)
        {
            months.push(month.clone());
            months.sort_by(|a, b| b.cmp(a));
        }

        let flavor = flavors
            .iter()
            .position(|f| Some(f) == active.flavor.as_ref());
        let month = months.iter().position(|m| Some(m) == active.month.as_ref());

        Ok(Self {
            flavors,
            months,
            flavor,
            month,
            focus: FLAVOR,
        })
    }

    pub fn handle_event(&mut self, event: &Event) -> Outcome {
        let Some(key) = event.as_key_press_event() else {
            return Outcome::Choosing;
        };

        match key.code {
            KeyCode::Esc => return Outcome::Cancelled,
            KeyCode::Enter => return Outcome::Applied(self.filter()),
            // With two fields, moving in either direction is the same
            KeyCode::Tab | KeyCode::BackTab | KeyCode::Up | KeyCode::Down => {
                self.focus = (self.focus + 1) % LABELS.len();
            }
            KeyCode::Left => self.select(-1),
            KeyCode::Right => self.select(1),
            _ => {}
        }

        Outcome::Choosing
    }

    /// Moves the value of the focused field, wrapping around through "All"
    fn select(&mut self, step: isize) {
        let (value, count) = if self.focus == FLAVOR {
            (&mut self.flavor, self.flavors.len())
        } else {
            (&mut self.month, self.months.len())
        };

        // Position 0 is "All", the rest are shifted by one
        let position = value.map_or(0, |i| i + 1) as isize;
        let position = (position + step).rem_euclid(count as isize + 1) as usize;
        *value = position.checked_sub(1);
    }

    fn filter(&self) -> db::Filter {
        db::Filter {
            flavor: self.flavor.map(|i| self.flavors[i].clone()),
            month: self.month.map(|i| self.months[i].clone()),
        }
    }

    pub fn render(&self, frame: &mut Frame, accent: Color) {
        let area = frame
            .area()
            .centered(Constraint::Length(50), Constraint::Length(4));
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .title(" Filter history ")
            .title_bottom(" ←/→ change  Tab next  Enter apply  Esc cancel ")
            .border_style(Style::new().fg(accent));
        let inner = block.inner(area);

        frame.render_widget(Clear, area);
        frame.render_widget(block, area);

        let rows: [Rect; 2] = Layout::vertical([Constraint::Length(1); 2]).areas(inner);
        let values = [
            self.flavor.map(|i| self.flavors[i].as_str()),
            self.month.map(|i| self.months[i].as_str()),
        ];

        for (index, (label, value)) in LABELS.iter().zip(values).enumerate() {
            let [label_area, value_area] =
                Layout::horizontal([Constraint::Length(LABEL_WIDTH), Constraint::Fill(1)])
                    .areas(rows[index]);
            let focused = index == self.focus;

            let label = Line::from(format!(" {label}"));
            let value = Line::from(format!("< {} >", value.unwrap_or("All")));

            frame.render_widget(if focused { label.bold() } else { label }, label_area);
            frame.render_widget(if focused { value.reversed() } else { value }, value_area);
        }
    }
}
