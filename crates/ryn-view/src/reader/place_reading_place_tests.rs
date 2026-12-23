//! The place that the user reads ([`ReaderModel::reading_place`]): Listen and a search start
//! there, also before the pages of the place are laid out.

use super::*;
use ryn_api::ReaderBook;

/// A book of two chapters that opens at offset 40 of its second chapter.
fn opened_at_a_place() -> ReaderModel {
    let book = ReaderBook {
        opened_from_device: None,
        book: BookId(1),
        title: "A book".into(),
        chapters: vec!["c0.xhtml".into(), "c1.xhtml".into()],
        chapter_lengths: vec![100; 2],
        toc: vec![],
        position: Some(ReadingPosition {
            chapter: "c1.xhtml".into(),
            offset: 40,
        }),
        language: None,
        bookmarks: vec![],
    };
    ReaderModel::new(
        Source::Library(LibraryId("a".into())),
        book,
        ReaderSettings::default(),
    )
}

#[test]
fn a_book_that_just_opened_is_at_its_reading_position() {
    let model = opened_at_a_place();
    assert_eq!(model.current_offset(), None, "no page is laid out");
    assert_eq!(model.reading_place(), (1, 40));
}

#[test]
fn a_press_on_the_text_of_another_chapter_does_not_move_the_place() {
    let mut model = opened_at_a_place();
    model.place.pressed_chapter = Some(0);
    assert_eq!(model.reading_place(), (1, 40));
}
