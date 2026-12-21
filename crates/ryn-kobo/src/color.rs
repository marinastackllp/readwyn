//! Highlight colours at the Kobo boundary.
//!
//! A Kobo stores a highlight's colour in the `INTEGER` column `Color` of the `Bookmark`
//! table. The research on a copy of the owner's Kobo Libra Colour found the values below.
//! This table is the only place that knows them; it converts in both directions. The
//! firmware draws the values 4 to 6 in grey; Readwyn writes only 0 to 3 ([`to_kobo`]).
//!
//! `Bookmark.Color` exists from database version 175 (firmware 4.39.22801); no build of
//! the 4.38 line has it. On a Kobo without the column, the read gives no colour for a
//! highlight (`ryn_device::DeviceAnnotation::color`): the sync changes no colour in the
//! library, a new highlight comes in as yellow, the Kobo shows each highlight in yellow,
//! and the Sync screen lists "Highlight colours" as not available
//! ([`crate::KoboDevice::unavailable`]).

use ryn_api::HighlightColor;

pub const COLOR_TABLE: [(i64, HighlightColor); 4] = [
    (0, HighlightColor::Yellow),
    (1, HighlightColor::Pink),
    (2, HighlightColor::Blue),
    (3, HighlightColor::Green),
];

/// The app colour of a Kobo `Color` value. A value that is not in the table, or no value
/// (older firmware has no `Color` column), is yellow.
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
