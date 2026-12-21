//! In the view Scroll, at the end of a book whose last chapter is shorter than the view,
//! the reader stores the end of the book and shows its last page.

use std::sync::Arc;

use ryn_api::reading_place::percent_at;
use ryn_api::{BookId, LibraryId, ReaderBook, ReaderSettings, ReadingView};

use crate::reader::geometry::Geometry;
use crate::reader::layout::{ChapterLayout, Page};
use crate::reader::model::{ReaderModel, SpreadRef};
use crate::reader::source::Source;

/// A book of two chapters: 300 characters, then a short last chapter of 20 (an "About the
/// author").
fn book() -> ReaderBook {
    ReaderBook {
        opened_from_device: None,
        book: BookId(7),
        title: "A book".into(),
        chapters: vec!["c0.xhtml".into(), "c1.xhtml".into()],
        chapter_lengths: vec![300, 20],
        toc: vec![],
        position: None,
        language: None,
        bookmarks: vec![],
    }
}

fn page(start: u32, end: u32, height: f32) -> Arc<Page> {
    Arc::new(Page {
        lines: vec![],
        images: vec![],
        rules: vec![],
        start,
        end,
        height,
    })
}

/// The view Scroll, 700 px high.
fn geometry() -> Geometry {
    Geometry {
        pages: 1,
        left: 0.0,
        page_width: 760.0,
        page_height: 700.0,
        margin_x: 100.0,
        margin_top: 0.0,
        margin_bottom: 0.0,
        head_top: 0.0,
        number_top: 0.0,
        turn_buttons: false,
        scroll: true,
        view_height: 700.0,
    }
}

#[test]
fn the_end_of_the_column_stores_the_end_of_the_book() {
    let settings = ReaderSettings {
        view: ReadingView::Scroll,
        ..ReaderSettings::default()
    };
    let mut model = ReaderModel::new(Source::Library(LibraryId("a".into())), book(), settings);
    model.pages.geometry = Some(geometry());
    // Chapter 0: three pages of the column (568 px of text each). Chapter 1: one page of
    // 60 px. Both are laid out in full.
    model.pages.layouts.insert(
        0,
        Arc::new(ChapterLayout {
            pages: vec![
                page(0, 100, 568.0),
                page(100, 200, 568.0),
                page(200, 300, 568.0),
            ],
            complete: true,
        }),
    );
    model.pages.layouts.insert(
        1,
        Arc::new(ChapterLayout {
            pages: vec![page(0, 20, 60.0)],
            complete: true,
        }),
    );
    // The user scrolled to the end of the book: the top of the view is 8 px into the last
    // page of chapter 0. Under it: 560 px of that page, then chapter 1 (40 px above it,
    // 60 px of text, 40 px under the book) ends at the bottom of the view.
    model.place.spread = SpreadRef {
        chapter: 0,
        page: 2,
    };
    model.place.scroll_y = 8.0;
    assert!(
        model.at_last_spread(),
        "the column is at the end of the book"
    );
    assert_eq!(model.percent(), 100, "the footer shows 100 %");

    let stored = model
        .save_position_request()
        .expect("a place to store")
        .position;
    let chapter = model
        .doc
        .book
        .chapter_index(&stored.chapter)
        .expect("a chapter of the book") as u32;
    // The core records the share of the text before the stored place as the progress
    // (`Core::reading_percent`): the same whole percent as `percent_at`.
    let progress = percent_at(&model.doc.book.chapter_lengths, chapter, stored.offset);
    assert_eq!(
        progress, 100,
        "bug: at the end of the book in the view Scroll the reader stores {stored:?}, \
         which is {progress} %, not the end of the book"
    );
    assert_eq!(
        model.current_page(),
        Some(4),
        "bug: at the end of the column the footer does not show the last page (4 of 4)"
    );
}
