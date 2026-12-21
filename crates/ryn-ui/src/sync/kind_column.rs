//! The kind column of the changes of a review (`.chg`, `SyncReview.dc.html`,
//! `ImportGoodreadsReview.dc.html`): the kind and the field of each change ("Update ·
//! Progress"). The column is `KIND_COLUMN` wide, or as wide as the widest kind of the list
//! (a longer translation), up to `KIND_COLUMN_MOST`: every change of the list starts its
//! content at one place. A kind that is wider still wraps in the column.

use std::collections::HashSet;

use crate::window::prelude::*;

/// The width of the kind column on the boards.
pub(crate) const KIND_COLUMN: f32 = 128.0;
/// The widest kind column: a wider column leaves the content of a change of the sheet of
/// 720 px less than 390 px.
const KIND_COLUMN_MOST: f32 = 200.0;

/// The width of the kind column of a list whose changes have the kinds `labels`
/// (`ryn_view::sync::change_label`), at 12 px and the weight 600.
pub(crate) fn width(window: &Window, t: &Theme, labels: impl IntoIterator<Item = String>) -> f32 {
    let mut seen = HashSet::new();
    labels
        .into_iter()
        .filter(|label| seen.insert(label.clone()))
        .map(|label| ui::text_width(window, &label, t.text.body.family, 12., 600.).ceil())
        .fold(KIND_COLUMN, f32::max)
        .min(KIND_COLUMN_MOST)
}

/// The lines of a review in the content of a change: 2 on the boards (`.rv`,
/// `-webkit-line-clamp: 2`). A kind column wider than [`KIND_COLUMN`] (a longer translation
/// of the kinds) leaves the content narrower, so the review gets a third line: it shows at
/// least the words that the board shows ("Hinzufügen · Rezension" in German).
pub(crate) fn review_lines(kind_column: f32) -> usize {
    if kind_column > KIND_COLUMN { 3 } else { 2 }
}

#[cfg(test)]
#[path = "kind_column_tests.rs"]
mod tests;
