//! The GPUI code of the library grid and list. The state and the actions are in
//! `ryn_view::library`.

pub(crate) mod actions;
pub(crate) mod add_menu;
pub(crate) mod book_menu;
pub(crate) mod cursor;
pub(crate) mod filter;
pub(crate) mod grid;
mod list_row;
pub(crate) mod search;
pub(crate) mod toolbar;
pub(crate) mod welcome;

/// The key of the element of a live status from its words: new words make a new node, and a
/// screen reader speaks a node of a live status as it shows (`docs/ui/accessibility.md`, "The
/// robots").
pub(crate) fn words_key(words: &str) -> usize {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    words.hash(&mut hasher);
    hasher.finish() as usize
}
