//! A spine that lists one file twice: the app takes the first chapter of the file, as the
//! core does (`ReaderBook::chapter_index`, `ryn_reader::ReaderDoc::chapter_index`). Before
//! the fix, the app took the last chapter of the file for a bookmark and a highlight, and
//! the first for the reading position.

use ryn_api::{ReaderBook, ReaderSettings, Timestamp};

use super::super::source::Source;
use super::*;

fn book() -> ReaderBook {
    ReaderBook {
        opened_from_device: None,
        book: BookId(1),
        title: "Book".into(),
        chapters: vec!["a.xhtml".into(), "b.xhtml".into(), "a.xhtml".into()],
        chapter_lengths: vec![100, 100, 100],
        toc: vec![],
        position: None,
        language: None,
        bookmarks: vec![Bookmark {
            id: "m".into(),
            position: ReadingPosition {
                chapter: "a.xhtml".into(),
                offset: 7,
            },
            title: None,
            text: String::new(),
            created: Timestamp(0),
        }],
    }
}

#[test]
fn a_bookmark_in_a_file_that_the_spine_lists_twice_is_in_its_first_chapter() {
    let book = book();
    let first = book.chapter_index("a.xhtml").unwrap() as u32;
    let model = ReaderModel::new(
        Source::Library(LibraryId("l".into())),
        book,
        ReaderSettings::default(),
    );
    assert_eq!(first, 0);
    assert_eq!(model.bookmark_place("m"), Some((first, 7)));
    assert_eq!(model.doc.chapter_numbers.get("b.xhtml"), Some(&1));
}
