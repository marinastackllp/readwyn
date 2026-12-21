//! The texts of a calibre library get the clean text rule (`docs/security.md`, "Clean
//! text").

use super::*;

#[test]
fn a_calibre_title_loses_its_hidden_characters() {
    assert_eq!(book_title("Dune\u{202e} \u{200b}Messiah"), "Dune Messiah");
    assert_eq!(book_title("Emma"), "Emma");
    assert_eq!(book_title("\u{200b}\u{2066}"), "Untitled");
    assert_eq!(book_title(""), "");
}

#[test]
fn calibre_names_lose_their_hidden_characters() {
    let names = vec![
        "Frank\u{200b} Herbert".to_owned(),
        "\u{feff}\u{2060}".to_owned(),
        "Tag\u{e0041}".to_owned(),
        "Zoo\t\nPress".to_owned(),
    ];
    assert_eq!(clean_names(&names), ["Frank Herbert", "Tag", "Zoo Press"]);
}
