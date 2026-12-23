use std::collections::HashSet;

use crate::window::prelude::*;

pub(crate) const KIND_COLUMN: f32 = 128.0;
const KIND_COLUMN_MOST: f32 = 200.0;

pub(crate) fn width(window: &Window, t: &Theme, labels: impl IntoIterator<Item = String>) -> f32 {
    let mut seen = HashSet::new();
    labels
        .into_iter()
        .filter(|label| seen.insert(label.clone()))
        .map(|label| ui::text_width(window, &label, t.text.body.family, 12., 600.).ceil())
        .fold(KIND_COLUMN, f32::max)
        .min(KIND_COLUMN_MOST)
}

pub(crate) fn review_lines(kind_column: f32) -> usize {
    if kind_column > KIND_COLUMN { 3 } else { 2 }
}

#[cfg(test)]
#[path = "kind_column_tests.rs"]
mod tests;
