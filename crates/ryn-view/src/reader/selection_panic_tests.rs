use std::sync::Arc;

use ryn_api::{BookId, LibraryId, ReaderBook, ReaderSettings};

use crate::reader::geometry::geometry;
use crate::reader::keyselect::KeyStep;
use crate::reader::layout::{ChapterLayout, Page};
use crate::reader::model::{ReaderModel, SpreadRef};
use crate::reader::source::Source;

fn page(start: u32, end: u32) -> Arc<Page> {
    Arc::new(Page {
        start,
        end,
        ..Page::default()
    })
}

/// A reader with two pages of spread, and a book of one chapter that is not laid out.
fn reader() -> ReaderModel {
    let mut model = ReaderModel::new(
        Source::Library(LibraryId("a".into())),
        ReaderBook {
            opened_from_device: None,
            book: BookId(1),
            title: "A book".into(),
            chapters: vec!["a".into()],
            chapter_lengths: vec![1000],
            toc: vec![],
            position: None,
            language: None,
            bookmarks: vec![],
        },
        ReaderSettings::default(),
    );
    let mut shown = geometry(1280.0, 694.0, &ReaderSettings::default(), false);
    shown.scroll = false;
    shown.pages = 2;
    model.pages.geometry = Some(shown);
    model
}

fn last_spread() -> SpreadRef {
    SpreadRef {
        chapter: 0,
        page: usize::MAX,
    }
}

#[test]
fn the_unresolved_last_spread_of_an_unloaded_chapter_shows_no_page_and_selects_nothing() {
    let mut model = reader();
    model.place.spread = last_spread();
    assert!(model.shown_layout_pages().is_empty());
    assert!(!model.select_by_key(KeyStep::NextWord));
    assert_eq!(model.marks.selection, None);
}

#[test]
fn the_unresolved_last_spread_of_a_chapter_laid_out_in_part_shows_no_page() {
    let mut model = reader();
    model.pages.layouts.insert(
        0,
        Arc::new(ChapterLayout {
            pages: vec![page(0, 100), page(100, 200)],
            complete: false,
        }),
    );
    assert_eq!(model.shown_layout_pages().len(), 2);
    model.place.spread = last_spread();
    assert!(model.shown_layout_pages().is_empty());
    assert_eq!(model.whole_words(0, 5..6), 5..6);
}
