mod digits;
mod heatmap;
mod logo;

use std::collections::HashMap;

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Style, Stylize},
    text::Line,
    widgets::{Block, BorderType, Paragraph},
};
use rusqlite::Connection;
use time::Date;

use super::theme;
use crate::db;

/// Width of the large logo plus its border and margin
const LOGO_PANEL_WIDTH: u16 = 32;
/// Narrowest space left for the figures before the logo is hidden
const MIN_FIGURES_WIDTH: u16 = 44;
const LARGE_CARD_HEIGHT: u16 = 7;
const SMALL_CARD_HEIGHT: u16 = 3;
/// More rows than any terminal shows
const RECENT_LIMIT: u32 = 100;

/// Everything the dashboard shows, read from the database
pub struct Data {
    today: Date,
    summary: db::Summary,
    recent: Vec<db::RecentCan>,
    days: HashMap<Date, u32>,
}

impl Data {
    pub fn load(conn: &Connection) -> color_eyre::Result<Self> {
        let today = db::now()?.date();

        Ok(Self {
            today,
            summary: db::summary(conn, today)?,
            recent: db::recent_cans(conn, RECENT_LIMIT)?,
            days: db::cans_per_day(conn, today.year())?,
        })
    }
}

pub fn render(frame: &mut Frame, area: Rect, data: &Data, accent: Color) {
    // The heatmap is dropped when it would squeeze out the figures
    let heatmap_height = if area.height > heatmap::HEIGHT + 2 * SMALL_CARD_HEIGHT {
        heatmap::HEIGHT
    } else {
        0
    };
    let [top, heatmap_area, help] = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(heatmap_height),
        Constraint::Length(1),
    ])
    .areas(area);

    // No empty panel when not even the small logo fits inside its border
    let logo_fits = usize::from(top.height) >= logo::SMALL.len() + 2
        && top.width >= LOGO_PANEL_WIDTH + MIN_FIGURES_WIDTH;
    let logo_width = if logo_fits { LOGO_PANEL_WIDTH } else { 0 };
    let [logo_area, right] =
        Layout::horizontal([Constraint::Length(logo_width), Constraint::Fill(1)]).areas(top);

    if logo_width > 0 {
        render_logo(frame, logo_area, accent);
    }
    render_figures(frame, right, data, accent);
    if heatmap_height > 0 {
        heatmap::render(frame, heatmap_area, data.today, &data.days, accent);
    }
    frame.render_widget(Line::from(" a add   t theme   q quit"), help);
}

pub(super) fn panel<'a>(title: impl Into<Line<'a>>, accent: Color) -> Block<'a> {
    Block::bordered()
        .border_type(BorderType::Rounded)
        .title(title)
        .border_style(Style::new().fg(accent))
}

fn render_logo(frame: &mut Frame, area: Rect, accent: Color) {
    let block = panel("", accent);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let lines: &[&str] = if usize::from(inner.height) >= logo::LARGE.len() {
        &logo::LARGE
    } else if usize::from(inner.height) >= logo::SMALL.len() {
        &logo::SMALL
    } else {
        return;
    };
    let width = lines[0].chars().count() as u16;
    let logo_area = inner.centered(
        Constraint::Length(width),
        Constraint::Length(lines.len() as u16),
    );
    let logo = Paragraph::new(lines.join("\n")).style(Style::new().fg(accent));
    frame.render_widget(logo, logo_area);
}

/// The four cards in a 2×2 grid, with the latest cans below
fn render_figures(frame: &mut Frame, area: Rect, data: &Data, accent: Color) {
    let card_height = if area.height >= 2 * LARGE_CARD_HEIGHT {
        LARGE_CARD_HEIGHT
    } else {
        SMALL_CARD_HEIGHT
    };
    let [first_row, second_row, recent] = Layout::vertical([
        Constraint::Length(card_height),
        Constraint::Length(card_height),
        Constraint::Fill(1),
    ])
    .areas(area);
    let halves = Layout::horizontal([Constraint::Fill(1); 2]);
    let [cans, spent] = halves.areas(first_row);
    let [caffeine, free] = halves.areas(second_row);

    let summary = &data.summary;
    let free_days = match summary.free_days {
        Some(days) => days.to_string(),
        None => "-".to_string(),
    };
    let cards = [
        (
            cans,
            " Cans this year ",
            vec![summary.cans_this_year.to_string()],
            "",
        ),
        (
            spent,
            " Spent this year ",
            // Cents are dropped when the card is too narrow for them
            vec![
                format!("${:.2}", summary.spent_this_year),
                format!("${:.0}", summary.spent_this_year),
            ],
            "",
        ),
        (
            caffeine,
            " Caffeine today ",
            vec![summary.caffeine_today.to_string()],
            "mg",
        ),
        (free, " Days without ", vec![free_days], ""),
    ];

    for (card, title, values, unit) in cards {
        let block = panel(title, accent);
        let inner = block.inner(card);
        frame.render_widget(block, card);
        render_value(frame, inner, &values, unit);
    }

    render_recent(frame, recent, &data.recent, accent);
}

/// Draws the first value that fits in large characters, or else plain text
pub(super) fn render_value(frame: &mut Frame, area: Rect, values: &[String], unit: &str) {
    let suffix = if unit.is_empty() {
        String::new()
    } else {
        format!(" {unit}")
    };
    let large = values
        .iter()
        .map(|value| digits::render(value))
        .find(|rows| {
            usize::from(area.height) >= digits::HEIGHT
                && rows[0].chars().count() + suffix.len() <= usize::from(area.width)
        });

    let lines: Vec<Line> = match large {
        Some(rows) => {
            let [top, middle, bottom] = rows;
            // The padding keeps the three rows aligned when centered
            let padding = " ".repeat(suffix.len());
            vec![
                Line::from(top + &padding),
                Line::from(middle + &padding),
                Line::from(bottom + &suffix),
            ]
        }
        None => vec![Line::from(format!("{}{suffix}", values[0])).bold()],
    };

    let value_area = area.centered_vertically(Constraint::Length(lines.len() as u16));
    frame.render_widget(Paragraph::new(lines).centered(), value_area);
}

fn render_recent(frame: &mut Frame, area: Rect, cans: &[db::RecentCan], accent: Color) {
    // Not worth showing without room for at least one can
    if area.height < 3 {
        return;
    }
    let block = panel(" Last cans ", accent);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if cans.is_empty() {
        frame.render_widget(Paragraph::new(" No cans yet. Press a to add one."), inner);
        return;
    }

    for (can, row) in cans.iter().zip(inner.rows()) {
        let [dot, flavor, price, date] = Layout::horizontal([
            Constraint::Length(3),
            Constraint::Fill(1),
            Constraint::Length(9),
            Constraint::Length(18),
        ])
        .areas(row);
        let drunk_at = db::format_datetime(can.drunk_at).unwrap_or_default();

        frame.render_widget(" ● ".fg(theme::parse_color(&can.color)), dot);
        frame.render_widget(can.flavor.as_str(), flavor);
        frame.render_widget(
            Line::from(format!("${:.2}", can.price)).right_aligned(),
            price,
        );
        frame.render_widget(Line::from(format!("{drunk_at} ")).right_aligned(), date);
    }
}
