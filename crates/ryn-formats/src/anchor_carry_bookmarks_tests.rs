use std::io::Write;

use ryn_api::Timestamp;
use ryn_fixtures::books::{self, BookSpec};

use super::*;

fn book(chapters: &[&[&str]]) -> BookText {
    let mut spec = BookSpec::new("Harbour", "Mira Okafor");
    let owned = |c: &&[&str]| c.iter().map(|p| (*p).to_owned()).collect();
    spec.chapters = chapters.iter().map(owned).collect();
    spec.markup = true;
    let mut file = tempfile::NamedTempFile::new().unwrap();
    file.write_all(&books::epub(&spec)).unwrap();
    BookText::open_for_reading(file.path()).unwrap()
}

fn carried(book: &BookText, chapter: usize, offset: u32, text: &str) -> (String, u32) {
    let place = carried_block(book, chapter, offset, 0, text);
    (place.chapter, place.offset)
}

fn carried_block(
    book: &BookText,
    chapter: usize,
    offset: u32,
    block: u32,
    text: &str,
) -> ReadingPosition {
    let mut bookmarks = [Bookmark {
        id: "one".into(),
        position: block_at(chapter, offset, block),
        title: None,
        text: text.into(),
        created: Timestamp(1),
    }];
    carry_bookmarks(book, &mut bookmarks);
    let [bookmark] = bookmarks;
    bookmark.position
}

fn block_at(chapter: usize, offset: u32, block: u32) -> ReadingPosition {
    let (chapter, offset) = at(chapter, offset);
    ReadingPosition {
        block,
        ..ReadingPosition::new(chapter, offset)
    }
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
fn a_bookmark_without_text_keeps_its_place() {
    let book = book(&[&["The lamp burns."], &["The tide."]]);
    for (offset, block) in [(0, 0), (16, 0), (17, 3), (900, 2)] {
        let kept = carried_block(&book, 1, offset, block, "");
        assert_eq!(kept, block_at(1, offset, block));
    }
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

#[test]
fn a_text_across_hidden_text_gives_its_place() {
    let ruby = "The <ruby>lamp<rt>light</rt></ruby> burns.";
    let book = book(&[&["The tide."], &["The boats.", ruby]]);
    assert_eq!(carried(&book, 1, 0, "The lamp burns."), at(2, 11));
}

#[test]
fn a_bookmark_at_a_picture_before_a_text_goes_to_that_picture_before_its_text() {
    let book = book(&[&["The lamp burns."], &["The tide.", "The boats are home."]]);
    let text = "The boats are home.";
    assert_eq!(carried_block(&book, 1, 0, 3, text), block_at(2, 10, 3));
    assert_eq!(carried_block(&book, 2, 10, 3, text), block_at(2, 10, 3));
}
