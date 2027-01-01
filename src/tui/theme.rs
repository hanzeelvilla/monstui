use ratatui::{
    Frame,
    crossterm::event::{Event, KeyCode},
    layout::Constraint,
    style::{Color, Style, Stylize},
    text::Line,
    widgets::{Block, BorderType, Clear, Paragraph},
};
use rusqlite::Connection;

use crate::db;

const DEFAULT_COLOR: Color = Color::White;

/// Color of the flavor, or the default one if there is no flavor or its color
/// is not a name or `#RRGGBB` value
fn color_of(flavor: Option<&db::Flavor>) -> Color {
    flavor.map_or(DEFAULT_COLOR, |f| parse_color(&f.color))
}

/// A color name or `#RRGGBB` value, or the default color if it is neither
pub fn parse_color(color: &str) -> Color {
    color.parse().unwrap_or(DEFAULT_COLOR)
}

/// Theme color for the saved flavor name
pub fn accent(conn: &Connection, name: Option<&str>) -> color_eyre::Result<Color> {
    let flavor = match name {
        Some(name) => db::find_flavor_by_name(conn, name)?,
        None => None,
    };
    Ok(color_of(flavor.as_ref()))
}

pub enum Outcome {
    Choosing,
    Cancelled,
    /// Holds the chosen flavor name, `None` for the default theme
    Chosen(Option<String>),
}

pub struct ThemeForm {
    flavors: Vec<db::Flavor>,
    /// Index in `flavors`, `None` means the default theme
    flavor: Option<usize>,
}

impl ThemeForm {
    /// Opens the popup showing the active theme
    pub fn new(conn: &Connection, active: Option<&str>) -> color_eyre::Result<Self> {
        let flavors = db::list_flavors(conn)?;
        let flavor = flavors.iter().position(|f| Some(f.name.as_str()) == active);

        Ok(Self { flavors, flavor })
    }

    pub fn handle_event(&mut self, event: &Event) -> Outcome {
        let Some(key) = event.as_key_press_event() else {
            return Outcome::Choosing;
        };

        match key.code {
            KeyCode::Esc => return Outcome::Cancelled,
            KeyCode::Enter => {
                let name = self.flavor.map(|i| self.flavors[i].name.clone());
                return Outcome::Chosen(name);
            }
            KeyCode::Left => self.select(-1),
            KeyCode::Right => self.select(1),
            _ => {}
        }

        Outcome::Choosing
    }

    /// Moves the selection, wrapping around through "Default"
    fn select(&mut self, step: isize) {
        // Position 0 is "Default", the flavors are shifted by one
        let position = self.flavor.map_or(0, |i| i + 1) as isize;
        let count = self.flavors.len() as isize + 1;
        self.flavor = ((position + step).rem_euclid(count) as usize).checked_sub(1);
    }

    /// The popup is drawn in the highlighted color as a preview
    pub fn render(&self, frame: &mut Frame) {
        let flavor = self.flavor.map(|i| &self.flavors[i]);
        let color = color_of(flavor);
        let name = flavor.map_or("Default", |f| f.name.as_str());

        let area = frame
            .area()
            .centered(Constraint::Length(50), Constraint::Length(3));
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .title(" Theme ")
            .title_bottom(" ←/→ change  Enter apply  Esc cancel ")
            .border_style(Style::new().fg(color));
        let value = Paragraph::new(Line::from(format!("< {name} >")).reversed())
            .style(Style::new().fg(color))
            .centered()
            .block(block);

        frame.render_widget(Clear, area);
        frame.render_widget(value, area);
    }
}
