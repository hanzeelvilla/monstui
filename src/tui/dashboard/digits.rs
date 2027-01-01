//! Large three-row characters for the dashboard figures

pub const HEIGHT: usize = 3;

fn glyph(c: char) -> [&'static str; HEIGHT] {
    match c {
        '0' => ["█▀█", "█ █", "▀▀▀"],
        '1' => ["▄█ ", " █ ", "▀▀▀"],
        '2' => ["▀▀█", "█▀▀", "▀▀▀"],
        '3' => ["▀▀█", "▀▀█", "▀▀▀"],
        '4' => ["█ █", "▀▀█", "  ▀"],
        '5' => ["█▀▀", "▀▀█", "▀▀▀"],
        '6' => ["█▀▀", "█▀█", "▀▀▀"],
        '7' => ["▀▀█", "  █", "  ▀"],
        '8' => ["█▀█", "█▀█", "▀▀▀"],
        '9' => ["█▀█", "▀▀█", "▀▀▀"],
        '$' => ["▄█▀", "▀█▄", "▄█▀"],
        '.' => [" ", " ", "▄"],
        '-' => ["   ", "▀▀▀", "   "],
        _ => ["   ", "   ", "   "],
    }
}

/// The text as three rows, with one column between characters
pub fn render(text: &str) -> [String; HEIGHT] {
    std::array::from_fn(|row| {
        text.chars()
            .map(|c| glyph(c)[row])
            .collect::<Vec<_>>()
            .join(" ")
    })
}
