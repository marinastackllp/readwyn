//! "Show in book" of a highlight in the Notebook opens the reader at the highlight. In the
//! view Pages, the page of the highlight is not stored as the reading position before the
//! user turns a page.
//!
//! `docs/features.md` row 10: "Show in book" opens "the reader at the highlight; the saved
//! place does not change until the user turns a page".

use std::sync::Arc;

use ryn_api::{
    Annotation, AnnotationAnchor, AnnotationKind, BookId, HighlightColor, LibraryId, ReaderBook,
    ReaderSettings, ReadingPosition, ReadingView,
};
use ryn_view::notebook::state::apply_open_at;
use ryn_view::reader::geometry::Geometry;
use ryn_view::reader::layout::{ChapterLayout, FragmentFont, Measure, Page};
use ryn_view::reader::model::ReaderModel;
use ryn_view::reader::source::Source;

/// A measure of fixed widths. The layouts of the test are complete and the model has no
/// layout key, so no layout uses it.
struct FakeMeasure;

impl Measure for FakeMeasure {
    fn width(&self, text: &str, _: FragmentFont, size: f32) -> f32 {
        text.chars().count() as f32 * size * 0.5
    }
    fn metrics(&self, _: FragmentFont, size: f32) -> (f32, f32) {
        (size * 0.8, size * 0.2)
    }
    fn x_for_char(&self, _: &str, _: FragmentFont, size: f32, index: usize) -> f32 {
        index as f32 * size * 0.5
    }
    fn char_at_x(&self, text: &str, _: FragmentFont, size: f32, x: f32) -> usize {
        ((x / (size * 0.5)).round().max(0.0) as usize).min(text.chars().count())
    }
}

/// A complete chapter of `pages` pages of 10 characters each.
fn layout(pages: u32) -> Arc<ChapterLayout> {
    Arc::new(ChapterLayout {
        pages: (0..pages)
            .map(|p| {
                Arc::new(Page {
                    lines: vec![],
                    images: vec![],
                    rules: vec![],
                    start: p * 10,
                    end: (p + 1) * 10,
                    height: 100.0,
                })
            })
            .collect(),
        complete: true,
    })
}

/// The view Pages, one page at a time.
fn pages_view() -> Geometry {
    Geometry {
        pages: 1,
        left: 0.0,
        page_width: 600.0,
        page_height: 800.0,
        margin_x: 40.0,
        margin_top: 60.0,
        margin_bottom: 56.0,
        head_top: 20.0,
        number_top: 760.0,
        turn_buttons: false,
        scroll: false,
        view_height: 800.0,
    }
}

#[test]
fn show_in_book_does_not_store_the_page_of_the_highlight_as_the_reading_position() {
    // The user reads chapter 3 of the book: the stored position is there.
    let reading = ReadingPosition {
        chapter: "c2.xhtml".into(),
        offset: 40,
    };
    let mut book = ReaderBook {
        opened_from_device: None,
        book: BookId(7),
        title: "A book".into(),
        chapters: (0..3).map(|c| format!("c{c}.xhtml")).collect(),
        chapter_lengths: vec![100; 3],
        toc: vec![],
        position: Some(reading.clone()),
        language: None,
        bookmarks: vec![],
    };
    // A highlight in the middle of the third page of chapter 1 (offsets 23 to 27).
    let highlight = Annotation {
        id: "h1".into(),
        source: "mac".into(),
        kind: AnnotationKind::Highlight,
        color: HighlightColor::Yellow,
        text: "word".into(),
        note: None,
        chapter_title: None,
        chapter_index: Some(0),
        chapter_progress: 0.23,
        created: None,
        modified: None,
        context: None,
        anchor: Some(AnnotationAnchor {
            chapter: "c0.xhtml".into(),
            start: 23,
            end: 27,
            rules: 1,
            book_hash: "hash".into(),
            before: String::new(),
            after: String::new(),
        }),
        location: None,
        page: None,
    };
    // "Show in book" in the Notebook: the reader opens at the highlight
    // (`crates/ryn-ui/src/notebook/screen.rs`, `open_book_at`).
    apply_open_at(&mut book, Some(&highlight), &[]);
    let mut model = ReaderModel::open(
        Source::Library(LibraryId("lib".into())),
        book,
        ReaderSettings {
            view: ReadingView::Pages,
            ..ReaderSettings::default()
        },
        false,
    );
    // The first frame lays out the chapter and shows the page of the highlight.
    model.pages.layouts.insert(0, layout(10));
    model.update_spread_layouts(pages_view(), &FakeMeasure);
    assert_eq!(
        (model.place.spread.chapter, model.place.spread.page),
        (0, 2),
        "the reader shows the page of the highlight"
    );
    // The frame at rest stores the position if it is new
    // (`crates/ryn-ui/src/reader/mod.rs`: `settle`, then `save_position`).
    assert!(model.settle(false));
    let stored = model.save_position_request().map(|r| r.position);
    assert!(
        stored.is_none() || stored.as_ref() == Some(&reading),
        "\"Show in book\" stored {stored:?} as the reading position before any page turn; \
         the place where the user was reading ({reading:?}) is lost"
    );
    // The user looks at the highlight and closes the book without a page turn.
    let closed = model.close_request().position;
    assert!(
        closed.is_none() || closed.as_ref() == Some(&reading),
        "closing the reader after \"Show in book\" stored {closed:?}; the place where the \
         user was reading ({reading:?}) is lost"
    );
}
