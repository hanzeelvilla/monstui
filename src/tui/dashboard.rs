use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    widgets::{Block, Paragraph},
};

use crate::db;

pub fn render(frame: &mut Frame, area: Rect, summary: &db::Summary) {
    let block = Block::bordered()
        .title(" monstui ")
        .title_bottom(" a add   q quit ");
    let inner = block.inner(area);
    frame.render_widget(block, area);

    // The rest is left for the logo and the heatmap
    let [cards, _] = Layout::vertical([Constraint::Length(3), Constraint::Fill(1)]).areas(inner);
    let areas: [Rect; 4] = Layout::horizontal([Constraint::Fill(1); 4]).areas(cards);

    let free_days = match summary.free_days {
        Some(days) => days.to_string(),
        None => "-".to_string(),
    };
    let figures = [
        (" Cans this year ", summary.cans_this_year.to_string()),
        (
            " Spent this year ",
            format!("${:.2}", summary.spent_this_year),
        ),
        (" Caffeine today ", format!("{} mg", summary.caffeine_today)),
        (" Days without ", free_days),
    ];

    for ((title, value), area) in figures.into_iter().zip(areas) {
        let card = Paragraph::new(value)
            .centered()
            .block(Block::bordered().title(title));
        frame.render_widget(card, area);
    }
}
