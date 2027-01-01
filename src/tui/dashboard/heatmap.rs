//! Yearly heatmap: one column per week, one row per weekday

use std::collections::HashMap;

use ratatui::{
    Frame,
    layout::{Constraint, Rect},
    style::{Color, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, BorderType, Paragraph},
};
use time::{Date, Month, util::days_in_year};

/// Border, month names and the seven weekdays
pub const HEIGHT: u16 = 10;

const DAY_LABELS: [&str; 7] = ["Mon", "", "Wed", "", "Fri", "", "Sun"];
const LABEL_WIDTH: usize = 5;

pub fn render(
    frame: &mut Frame,
    area: Rect,
    today: Date,
    days: &HashMap<Date, u32>,
    accent: Color,
) {
    let year = today.year();
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .title(format!(" {year} "))
        .border_style(Style::new().fg(accent));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let Ok(first) = Date::from_ordinal_date(year, 1) else {
        return;
    };
    // Days of the first week that belong to the previous year
    let offset = usize::from(first.weekday().number_days_from_monday());
    let week_of = |date: Date| (offset + usize::from(date.ordinal()) - 1) / 7;
    let weeks = (offset + usize::from(days_in_year(year))).div_ceil(7);

    // Wide terminals get two columns per week; narrow ones only show the
    // latest weeks that fit
    let available = usize::from(inner.width).saturating_sub(LABEL_WIDTH);
    let cell = if available >= weeks * 2 { 2 } else { 1 };
    let visible = weeks.min(available / cell);
    let start = (week_of(today) + 1)
        .saturating_sub(visible)
        .min(weeks - visible);

    let mut lines = vec![month_names(year, start, visible, cell, week_of)];
    for (weekday, label) in DAY_LABELS.iter().enumerate() {
        let mut spans = vec![Span::raw(format!(" {label:<3} "))];
        for week in start..start + visible {
            let date = (week * 7 + weekday)
                .checked_sub(offset)
                .and_then(|day| Date::from_ordinal_date(year, day as u16 + 1).ok());
            spans.push(match date {
                Some(date) => day_cell(days.get(&date).copied().unwrap_or_default(), accent),
                None => Span::raw(" "),
            });
            if cell == 2 {
                spans.push(Span::raw(" "));
            }
        }
        lines.push(Line::from(spans));
    }

    let width = (LABEL_WIDTH + visible * cell) as u16;
    frame.render_widget(
        Paragraph::new(lines),
        inner.centered_horizontally(Constraint::Length(width)),
    );
}

/// The more cans in a day, the more solid its cell
fn day_cell(cans: u32, accent: Color) -> Span<'static> {
    match cans {
        0 => "·".dark_gray(),
        1 => "▒".fg(accent),
        2 => "▓".fg(accent),
        _ => "█".fg(accent),
    }
}

/// Each month name starts above the week of its first day
fn month_names(
    year: i32,
    start: usize,
    visible: usize,
    cell: usize,
    week_of: impl Fn(Date) -> usize,
) -> Line<'static> {
    let mut names = " ".repeat(LABEL_WIDTH);
    let mut month = Month::January;

    loop {
        if let Ok(first) = Date::from_calendar_date(year, month, 1)
            && let Some(week) = week_of(first).checked_sub(start)
            && week < visible
        {
            let column = LABEL_WIDTH + week * cell;
            if column >= names.len() {
                names.push_str(&" ".repeat(column - names.len()));
                names.extend(month.to_string().chars().take(3));
            }
        }

        month = month.next();
        if month == Month::January {
            break;
        }
    }

    Line::from(names)
}
