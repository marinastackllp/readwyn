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

/// The key of a live status from its words: a screen reader speaks a live node as it shows, so new
/// words need a new node.
pub(crate) fn words_key(words: &str) -> usize {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    words.hash(&mut hasher);
    hasher.finish() as usize
}
