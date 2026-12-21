use super::super::tests::highlight;
use super::*;

#[test]
fn a_highlight_in_a_chapter_with_a_length_but_no_name_keeps_the_start_of_the_reader() {
    // A reply of a paired server can give more lengths than chapters.
    let mut book = ReaderBook {
        opened_from_device: None,
        book: BookId(1),
        title: "Book".into(),
        chapters: vec!["one.xhtml".into()],
        chapter_lengths: vec![10, 10],
        toc: vec![],
        position: None,
        language: None,
        bookmarks: vec![],
    };
    let mut at = highlight("a", HighlightColor::Yellow);
    at.chapter_index = Some(1);
    at.chapter_progress = 0.5;
    apply_open_at(&mut book, Some(&at), &[]);
    assert_eq!(book.position, None);
}
