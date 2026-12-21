//! The labels of the table of contents of a book to split or merge get the clean text
//! rule (`docs/security.md`, "Clean text").

use super::*;

#[test]
fn a_label_loses_its_hidden_characters() {
    assert_eq!(words("  \u{2067}Zoo\u{2069}\n Chapter "), "Zoo Chapter");
    assert_eq!(
        words("\u{61c}\u{200f}Chapter 3\u{2066}\u{202d}"),
        "Chapter 3"
    );
    assert_eq!(words("\u{e0043}\u{e0048}"), "");
}
