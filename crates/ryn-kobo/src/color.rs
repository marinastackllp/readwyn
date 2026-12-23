//! The firmware draws the values 4 to 6 in grey, so Readwyn writes only 0 to 3.

use ryn_api::HighlightColor;

pub const COLOR_TABLE: [(i64, HighlightColor); 4] = [
    (0, HighlightColor::Yellow),
    (1, HighlightColor::Pink),
    (2, HighlightColor::Blue),
    (3, HighlightColor::Green),
];

pub fn from_kobo(value: Option<i64>) -> HighlightColor {
    value
        .and_then(|v| COLOR_TABLE.iter().find(|(k, _)| *k == v))
        .map_or(HighlightColor::Yellow, |(_, c)| *c)
}

pub fn to_kobo(color: HighlightColor) -> i64 {
    COLOR_TABLE
        .iter()
        .find(|(_, c)| *c == color)
        .map(|(k, _)| *k)
        .expect("every app colour is in the table")
}

#[cfg(test)]
#[path = "color_tests.rs"]
mod tests;
