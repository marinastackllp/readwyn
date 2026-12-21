//! A jump to the last spread of the book (End, ⌘↓, the contents, the slider) does not read
//! the book to its end: the reader stores the place of the spread and its percent, not
//! 100 % (a choice of 2026-12-08: a jump to the last page does not mark the book
//! finished). A turn or a scroll to the last spread is the end of the book, as before.
//! Before the fix, a jump to the last spread stored the end of the text, and the core
//! recorded 100 %: the book was read, and it opened at its start the next time.

use std::sync::Arc;
use std::time::Instant;

use ryn_api::reading_place::percent_at;
use ryn_api::{BookId, LibraryId, ReaderBook, ReaderSettings, ReadingView};

use crate::reader::geometry::{self, Geometry};
use crate::reader::layout::{ChapterLayout, Fragment, FragmentFont, Line, Measure, Page};
use crate::reader::model::ReaderModel;
use crate::reader::source::Source;
use crate::reader::turn::Direction;

/// A book of two chapters: 100 characters, then 40.
fn book() -> ReaderBook {
    ReaderBook {
        opened_from_device: None,
        book: BookId(7),
        title: "A book".into(),
        chapters: vec!["c0.xhtml".into(), "c1.xhtml".into()],
        chapter_lengths: vec![100, 40],
        toc: vec![],
        position: None,
        language: None,
        bookmarks: vec![],
    }
}

/// A line of five characters from `start`, at `top` of its page.
fn line(start: u32, top: f32, height: f32) -> Line {
    Line {
        top,
        height,
        baseline: height * 0.8,
        fragments: vec![Fragment {
            text: "words".into(),
            start,
            x: 0.0,
            width: 50.0,
            size: 10.0,
            font: FragmentFont::default(),
            shift: 0.0,
            underline: false,
            strikethrough: false,
            overline: false,
            link: None,
            math: None,
            generated: false,
            ruby: None,
        }],
        marker: None,
        hyphen: None,
        generated: Vec::new(),
    }
}

/// A complete layout of pages of 10 characters in two lines, `height` px high, up to
/// `end`.
fn layout(end: u32, height: f32) -> Arc<ChapterLayout> {
    Arc::new(ChapterLayout {
        pages: (0..end / 10)
            .map(|p| {
                Arc::new(Page {
                    lines: vec![
                        line(p * 10, 0.0, height / 2.0),
                        line(p * 10 + 5, height / 2.0, height / 2.0),
                    ],
                    images: vec![],
                    rules: vec![],
                    start: p * 10,
                    end: (p + 1) * 10,
                    height,
                })
            })
            .collect(),
        complete: true,
    })
}

/// A measure for a test whose layouts are given: nothing is measured.
struct NoMeasure;

impl Measure for NoMeasure {
    fn width(&self, _: &str, _: FragmentFont, _: f32) -> f32 {
        0.0
    }
    fn metrics(&self, _: FragmentFont, size: f32) -> (f32, f32) {
        (size, 0.0)
    }
    fn x_for_char(&self, _: &str, _: FragmentFont, _: f32, _: usize) -> f32 {
        0.0
    }
    fn char_at_x(&self, _: &str, _: FragmentFont, _: f32, _: f32) -> usize {
        0
    }
}

fn model(settings: ReaderSettings, page_height: f32) -> ReaderModel {
    let mut model = ReaderModel::new(Source::Library(LibraryId("a".into())), book(), settings);
    model.pages.layouts.insert(0, layout(100, page_height));
    model.pages.layouts.insert(1, layout(40, page_height));
    model
}

/// The whole percent of the stored place of `model`, as the core records it
/// (`Core::reading_percent`).
fn stored_percent(model: &mut ReaderModel) -> u64 {
    let stored = model
        .save_position_request()
        .expect("a place to store")
        .position;
    let chapter = model
        .doc
        .book
        .chapter_index(&stored.chapter)
        .expect("a chapter of the book") as u32;
    percent_at(&model.doc.book.chapter_lengths, chapter, stored.offset)
}

fn turn(model: &mut ReaderModel, direction: Direction) {
    let to = model
        .turn_destination(direction, None)
        .expect("a spread to turn to");
    model.begin_turn(to, direction, Instant::now());
    assert!(model.finish_turn());
}

#[test]
fn a_jump_to_the_last_spread_of_the_view_pages_is_not_the_end_of_the_book() {
    let settings = ReaderSettings::default();
    let geometry = geometry::geometry(1280.0, 700.0, &settings, false);
    assert_eq!(geometry.pages, 2);
    let mut model = model(settings, 100.0);
    model.pages.geometry = Some(geometry);
    let (chapter, offset) = model.end_of_book(true);
    model.go_to(chapter, offset);
    model.update_spread_layouts(geometry, &NoMeasure);
    assert!(model.at_last_spread(), "End shows the last spread");
    assert!(
        model.percent() < 100,
        "after a jump, the last spread says {} %",
        model.percent()
    );
    let percent = stored_percent(&mut model);
    assert!(
        percent < 100,
        "a jump to the last spread stores a place of {percent} %: the book is read"
    );
    // A turn back and a turn forward reach the last spread by reading: the end of the book.
    turn(&mut model, Direction::Backward);
    turn(&mut model, Direction::Forward);
    assert!(model.at_last_spread());
    assert_eq!(model.percent(), 100);
    assert_eq!(stored_percent(&mut model), 100);
}

/// The view Scroll, 700 px high.
fn scroll_geometry() -> Geometry {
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
fn a_jump_to_the_end_of_the_column_is_not_the_end_of_the_book() {
    let settings = ReaderSettings {
        view: ReadingView::Scroll,
        ..ReaderSettings::default()
    };
    let geometry = scroll_geometry();
    let mut model = model(settings, 300.0);
    model.pages.geometry = Some(geometry);
    let (chapter, offset) = model.end_of_book(true);
    model.go_to(chapter, offset);
    model.update_column(geometry, &NoMeasure);
    assert!(
        model.place.target.is_none(),
        "the place of the jump is found"
    );
    assert!(model.at_last_spread(), "⌘↓ shows the end of the column");
    assert!(
        model.percent() < 100,
        "after a jump, the end of the column says {} %",
        model.percent()
    );
    let percent = stored_percent(&mut model);
    assert!(
        percent < 100,
        "a jump to the end of the column stores a place of {percent} %: the book is read"
    );
    // A scroll back and a scroll to the end reach the end by reading.
    assert!(model.scroll_by(-200.0));
    model.scroll_by(400.0);
    assert!(model.at_last_spread());
    assert_eq!(model.percent(), 100);
    assert_eq!(stored_percent(&mut model), 100);
}
