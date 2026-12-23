use std::sync::Arc;

use ryn_api::{ReaderBook, ReaderSettings};

use super::super::geometry::geometry;
use super::super::layout::Page;
use super::super::model::SpreadRef;
use super::super::source::Source;
use super::*;

fn page(start: u32, end: u32) -> Arc<Page> {
    Arc::new(Page {
        start,
        end,
        ..Page::default()
    })
}

fn mark(offset: u32) -> Bookmark {
    Bookmark {
        id: offset.to_string(),
        position: ReadingPosition {
            chapter: "c".into(),
            offset,
        },
        title: None,
        text: String::new(),
        created: Timestamp(0),
    }
}

/// A reader of a book of a library with two pages of spread, and the first two pages of
/// its chapter laid out, each with a bookmark.
fn reader() -> ReaderModel {
    let mut model = ReaderModel::new(
        Source::Library(LibraryId("a".into())),
        ReaderBook {
            opened_from_device: None,
            book: BookId(1),
            title: "Book".into(),
            chapters: vec!["c".into()],
            chapter_lengths: vec![1000],
            toc: vec![],
            position: None,
            language: None,
            bookmarks: vec![],
        },
        ReaderSettings::default(),
    );
    model.doc.book.bookmarks = vec![mark(5), mark(100)];
    model.pages.layouts.insert(
        0,
        Arc::new(ChapterLayout {
            pages: vec![page(5, 100), page(100, 200)],
            complete: false,
        }),
    );
    let mut shown = geometry(1280.0, 694.0, &model.doc.settings, false);
    shown.scroll = false;
    shown.pages = 2;
    model.pages.geometry = Some(shown);
    model
}

#[test]
fn the_unresolved_last_spread_of_a_chapter_laid_out_in_part_shows_no_bookmark() {
    let mut model = reader();
    assert_eq!(model.shown_bookmarks(), ["5", "100"]);
    model.place.spread = SpreadRef {
        chapter: 0,
        page: usize::MAX,
    };
    assert!(model.shown_bookmarks().is_empty());
    assert!(!model.page_is_marked(0, usize::MAX));
}
