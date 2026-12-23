//! The places of the bookmarks of another file of a book: `carry_bookmarks`.

use std::io::Write;

use ryn_api::Timestamp;
use ryn_fixtures::books::{self, BookSpec};

use super::*;

/// A book with the paragraphs of each chapter: `OEBPS/text/chapter1.xhtml` and so on.
fn book(chapters: &[&[&str]]) -> BookText {
    let mut spec = BookSpec::new("Harbour", "Mira Okafor");
    let owned = |c: &&[&str]| c.iter().map(|p| (*p).to_owned()).collect();
    spec.chapters = chapters.iter().map(owned).collect();
    spec.markup = true;
    let mut file = tempfile::NamedTempFile::new().unwrap();
    file.write_all(&books::epub(&spec)).unwrap();
    BookText::open_for_reading(file.path()).unwrap()
}

/// The place of a bookmark of `text` at `offset` of chapter `chapter` in `book`.
fn carried(book: &BookText, chapter: usize, offset: u32, text: &str) -> (String, u32) {
    let mut bookmarks = [Bookmark {
        id: "one".into(),
        position: ReadingPosition {
            chapter: format!("OEBPS/text/chapter{chapter}.xhtml"),
            offset,
        },
        title: None,
        text: text.into(),
        created: Timestamp(1),
    }];
    carry_bookmarks(book, &mut bookmarks);
    let [bookmark] = bookmarks;
    (bookmark.position.chapter, bookmark.position.offset)
}

fn at(chapter: usize, offset: u32) -> (String, u32) {
    (format!("OEBPS/text/chapter{chapter}.xhtml"), offset)
}

fn no_page() -> (String, u32) {
    (String::new(), 0)
}

#[test]
fn a_text_in_another_chapter_gives_its_place() {
    let book = book(&[&["The lamp burns."], &["The tide.", "The boats are home."]]);
    assert_eq!(carried(&book, 1, 0, "The boats are home."), at(2, 10));
}

#[test]
fn a_text_that_goes_on_in_the_next_chapters_gives_its_start() {
    let book = book(&[
        &["The lamp burns."],
        &["The tide."],
        &["The boats are home."],
    ]);
    let text = "burns. The tide. The boats";
    assert_eq!(carried(&book, 3, 0, text), at(1, 9));
}

#[test]
fn a_text_that_is_not_in_the_book_has_no_page() {
    let book = book(&[&["The lamp burns."], &["The tide."]]);
    assert_eq!(carried(&book, 2, 0, "The boats are home."), no_page());
}

#[test]
fn a_bookmark_without_text_has_no_page() {
    let book = book(&[&["The lamp burns."]]);
    assert_eq!(carried(&book, 1, 0, ""), no_page());
}

#[test]
fn a_bookmark_in_a_chapter_that_the_book_does_not_have_keeps_its_place() {
    let book = book(&[&["The lamp burns."]]);
    assert_eq!(carried(&book, 7, 3, "The boats are home."), at(7, 3));
}

#[test]
fn a_text_at_two_places_gives_a_page_only_at_the_place_of_the_bookmark() {
    let book = book(&[&["The end."], &["The tide.", "The end."], &["The boats."]]);
    assert_eq!(carried(&book, 3, 0, "The end."), no_page());
    assert_eq!(carried(&book, 2, 10, "The end."), at(2, 10));
    assert_eq!(carried(&book, 2, 9, "The end."), at(2, 9), "at the space");
}

/// The bookmark keeps the shown text: the reading of ruby is not in it.
#[test]
fn a_text_across_hidden_text_gives_its_place() {
    let ruby = "The <ruby>lamp<rt>light</rt></ruby> burns.";
    let book = book(&[&["The tide."], &["The boats.", ruby]]);
    assert_eq!(carried(&book, 1, 0, "The lamp burns."), at(2, 11));
}
