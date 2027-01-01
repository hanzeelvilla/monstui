//! Statistics of the current year

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Style, Stylize},
    text::{Line, Span},
    widgets::Paragraph,
};
use rusqlite::Connection;
use time::{Month, Weekday, util::days_in_year};

use super::{
    dashboard::{panel, render_value},
    theme,
};
use crate::db;

/// Days of the year needed before projecting, as fewer give absurd figures
const MIN_DAYS_TO_PROJECT: u16 = 8;
const LARGE_CARD_HEIGHT: u16 = 7;
const SMALL_CARD_HEIGHT: u16 = 4;
/// Seven weekdays plus the border
const TYPICAL_HEIGHT: u16 = 9;
/// Smallest useful height of the monthly chart
const MIN_MONTHS_HEIGHT: u16 = 8;

struct Favorite {
    name: String,
    color: Color,
    cans: u32,
    /// Percentage of the cans of the year
    share: u32,
}

/// Everything the stats screen shows, computed from the cans of the year
pub struct Data {
    favorite: Option<Favorite>,
    projected_cans: Option<u32>,
    projected_spend: Option<f64>,
    months: [u32; 12],
    /// Starting on Monday
    weekdays: [u32; 7],
    hours: [u32; 24],
    typical_day: Option<Weekday>,
    typical_hour: Option<u8>,
}

impl Data {
    pub fn load(conn: &Connection) -> color_eyre::Result<Self> {
        let today = db::now()?.date();
        // Newest first, which settles ties in favor of the most recent
        let cans: Vec<db::Entry> = db::list_entries(conn, &db::Filter::default())?
            .into_iter()
            .filter(|can| can.drunk_at.year() == today.year())
            .collect();

        let mut months = [0; 12];
        let mut weekdays = [0; 7];
        let mut hours = [0; 24];
        for can in &cans {
            months[usize::from(u8::from(can.drunk_at.month())) - 1] += 1;
            weekdays[usize::from(can.drunk_at.weekday().number_days_from_monday())] += 1;
            hours[usize::from(can.drunk_at.hour())] += 1;
        }

        let favorite = match most_frequent(cans.iter().map(|can| can.flavor.as_str())) {
            Some((name, count)) => Some(Favorite {
                name: name.to_string(),
                color: db::find_flavor_by_name(conn, name)?
                    .map_or(Color::Reset, |f| theme::parse_color(&f.color)),
                cans: count,
                share: (f64::from(count) * 100.0 / cans.len() as f64).round() as u32,
            }),
            None => None,
        };

        // Cans dated after today are not part of the average so far
        let so_far: Vec<&db::Entry> = cans.iter().filter(|c| c.drunk_at.date() <= today).collect();
        let scale = (today.ordinal() >= MIN_DAYS_TO_PROJECT)
            .then(|| f64::from(days_in_year(today.year())) / f64::from(today.ordinal()));

        Ok(Self {
            favorite,
            projected_cans: scale.map(|s| (so_far.len() as f64 * s).round() as u32),
            projected_spend: scale.map(|s| so_far.iter().fold(0.0, |total, c| total + c.price) * s),
            months,
            weekdays,
            hours,
            typical_day: most_frequent(cans.iter().map(|can| can.drunk_at.weekday()))
                .map(|(day, _)| day),
            typical_hour: most_frequent(cans.iter().map(|can| can.drunk_at.hour()))
                .map(|(hour, _)| hour),
        })
    }
}

/// The most repeated item and its count; ties go to the one seen first
fn most_frequent<T: PartialEq + Copy>(items: impl Iterator<Item = T>) -> Option<(T, u32)> {
    let mut counts: Vec<(T, u32)> = Vec::new();
    for item in items {
        match counts.iter_mut().find(|(seen, _)| *seen == item) {
            Some((_, count)) => *count += 1,
            None => counts.push((item, 1)),
        }
    }
    counts
        .into_iter()
        .reduce(|best, next| if next.1 > best.1 { next } else { best })
}

pub fn render(frame: &mut Frame, area: Rect, data: &Data, accent: Color) {
    let card_height = if area.height > LARGE_CARD_HEIGHT + MIN_MONTHS_HEIGHT + TYPICAL_HEIGHT {
        LARGE_CARD_HEIGHT
    } else {
        SMALL_CARD_HEIGHT
    };
    // The typical day and hour are the first charts to go
    let typical_height = if area.height > card_height + MIN_MONTHS_HEIGHT + TYPICAL_HEIGHT {
        TYPICAL_HEIGHT
    } else {
        0
    };
    let [cards, months, typical, help] = Layout::vertical([
        Constraint::Length(card_height),
        Constraint::Fill(1),
        Constraint::Length(typical_height),
        Constraint::Length(1),
    ])
    .areas(area);

    render_cards(frame, cards, data, accent);
    render_months(frame, months, data, accent);
    if typical_height > 0 {
        let [day, hour] = Layout::horizontal([Constraint::Fill(1); 2]).areas(typical);
        render_weekdays(frame, day, data, accent);
        render_hours(frame, hour, data, accent);
    }
    frame.render_widget(Line::from(" a add   t theme   q quit"), help);
}

fn render_cards(frame: &mut Frame, area: Rect, data: &Data, accent: Color) {
    let [favorite, cans, spend] = Layout::horizontal([Constraint::Fill(1); 3]).areas(area);

    let block = panel(" Favorite flavor ", accent);
    let inner = block.inner(favorite);
    frame.render_widget(block, favorite);
    let lines = match &data.favorite {
        Some(favorite) => vec![
            Line::from(vec![
                "● ".fg(favorite.color),
                Span::from(favorite.name.as_str()).bold(),
            ]),
            Line::from(format!(
                "{} cans · {}% of year",
                favorite.cans, favorite.share
            )),
        ],
        None => vec![Line::from("No cans yet")],
    };
    let text_area = inner.centered_vertically(Constraint::Length(lines.len() as u16));
    frame.render_widget(Paragraph::new(lines).centered(), text_area);

    let projected_cans = match data.projected_cans {
        Some(count) => vec![count.to_string()],
        None => vec!["-".to_string()],
    };
    let projected_spend = match data.projected_spend {
        Some(spend) => vec![format!("${spend:.0}")],
        None => vec!["-".to_string()],
    };

    for (card, title, values) in [
        (cans, " Projected cans ", projected_cans),
        (spend, " Projected spend ", projected_spend),
    ] {
        let block = panel(title, accent);
        let inner = block.inner(card);
        frame.render_widget(block, card);
        let [value, caption] =
            Layout::vertical([Constraint::Fill(1), Constraint::Length(1)]).areas(inner);
        render_value(frame, value, &values, "");
        frame.render_widget(Line::from("by December 31").centered(), caption);
    }
}

/// Vertical bars as rows of text, from top to bottom. Each value takes `slot`
/// columns, of which `bar` are filled
fn columns(values: &[u32], height: usize, bar: usize, slot: usize) -> Vec<String> {
    const EIGHTHS: [&str; 9] = [" ", "▁", "▂", "▃", "▄", "▅", "▆", "▇", "█"];
    let max = values.iter().copied().max().unwrap_or_default().max(1);

    (0..height)
        .rev()
        .map(|row| {
            values
                .iter()
                .map(|&value| {
                    // Rounded up, so that a single can is still visible
                    let total = (value as usize * height * 8).div_ceil(max as usize);
                    let filled = total.saturating_sub(row * 8).min(8);
                    EIGHTHS[filled].repeat(bar) + &" ".repeat(slot - bar)
                })
                .collect()
        })
        .collect()
}

fn render_months(frame: &mut Frame, area: Rect, data: &Data, accent: Color) {
    let block = panel(" Cans per month ", accent);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let slot = usize::from(inner.width / 12).clamp(1, 7);
    let bar = slot.saturating_sub(if slot >= 4 { 3 } else { 1 }).max(1);
    // Two rows are left for the counts and the month names
    let height = usize::from(inner.height.saturating_sub(2));

    let mut lines: Vec<Line> = columns(&data.months, height, bar, slot)
        .into_iter()
        .map(|row| Line::from(row).fg(accent))
        .collect();

    let mut counts = String::new();
    let mut names = String::new();
    let mut month = Month::January;
    for cans in data.months {
        let count = if cans > 0 && slot >= 4 {
            cans.to_string()
        } else {
            String::new()
        };
        counts.push_str(&format!("{count:^bar$}{:gap$}", "", gap = slot - bar));

        // Only the initial fits in very narrow terminals
        let letters = if slot >= 4 { 3 } else { 1 };
        let name: String = month.to_string().chars().take(letters).collect();
        names.push_str(&format!("{name:^bar$}"));
        names.push_str(&" ".repeat(slot.saturating_sub(name.len().max(bar))));
        month = month.next();
    }
    lines.push(Line::from(counts));
    lines.push(Line::from(names));

    let width = (slot * 12) as u16;
    frame.render_widget(
        Paragraph::new(lines),
        inner.centered_horizontally(Constraint::Length(width)),
    );
}

fn render_weekdays(frame: &mut Frame, area: Rect, data: &Data, accent: Color) {
    let title = match data.typical_day {
        Some(day) => format!(" Typical day · {day} "),
        None => " Typical day ".to_string(),
    };
    let block = panel(title, accent);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    // Room for the day name and the count around the bar
    let width = usize::from(inner.width.saturating_sub(13)).min(30);
    let max = data
        .weekdays
        .iter()
        .copied()
        .max()
        .unwrap_or_default()
        .max(1);
    let mut day = Weekday::Monday;
    let lines: Vec<Line> = data
        .weekdays
        .iter()
        .map(|&cans| {
            let length = (cans as usize * width).div_ceil(max as usize);
            let name: String = day.to_string().chars().take(3).collect();
            day = day.next();
            Line::from(vec![
                Span::from(format!("  {name}  ")),
                format!("{:<width$}", "█".repeat(length)).fg(accent),
                Span::from(format!(" {cans:>3}")),
            ])
        })
        .collect();
    frame.render_widget(Paragraph::new(lines), inner);
}

fn render_hours(frame: &mut Frame, area: Rect, data: &Data, accent: Color) {
    let title = match data.typical_hour {
        Some(hour) => format!(" Typical hour · {hour:02}:00 "),
        None => " Typical hour ".to_string(),
    };
    let block = panel(title, accent);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let slot = usize::from(inner.width / 24).clamp(1, 3);
    // The last row is the time axis
    let height = usize::from(inner.height.saturating_sub(1));
    let mut lines: Vec<Line> = columns(&data.hours, height, slot, slot)
        .into_iter()
        .map(|row| Line::styled(row, Style::new().fg(accent)))
        .collect();

    let mut axis = String::new();
    for hour in [0, 6, 12, 18, 23] {
        let column = hour * slot;
        axis.push_str(&" ".repeat(column.saturating_sub(axis.len())));
        axis.push_str(&hour.to_string());
    }
    let width = (24 * slot).max(axis.len()) as u16;
    lines.push(Line::from(axis));

    frame.render_widget(
        Paragraph::new(lines),
        inner.centered_horizontally(Constraint::Length(width)),
    );
}
