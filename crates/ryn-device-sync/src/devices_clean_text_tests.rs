//! The texts that a device gives get the clean text rule (`docs/security.md`, "Clean
//! text").

use super::*;

#[test]
fn the_title_of_a_book_on_a_device_loses_its_hidden_characters() {
    assert_eq!(
        book_title("\u{2067}Zoo\u{2069} Tale\u{200b}", "Books/a.epub"),
        "Zoo Tale"
    );
}

#[test]
fn a_title_of_only_hidden_characters_gives_the_name_of_the_file() {
    assert_eq!(
        book_title("\u{200b}\u{feff}", "Books/Zoo \u{202e}Tale.kepub.epub"),
        "Zoo Tale.kepub"
    );
    assert_eq!(book_title("\u{200b}", "Books/\u{200b}.epub"), "");
}
