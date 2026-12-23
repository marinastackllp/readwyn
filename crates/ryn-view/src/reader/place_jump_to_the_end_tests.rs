//! A jump to the last spread of the book (End, ⌘↓, the contents, the slider) does not read
//! the book to its end: the reader stores the place of the spread and its percent, not
//! 100 % (a choice of 2026-12-08: a jump to the last page does not mark the book
//! finished). A turn or a scroll to the last spread is the end of the book, as before.
//! Before the fix, a jump to the last spread stored the end of the text, and the core
//! recorded 100 %: the book was read, and it opened at its start the next time.
//!
//! The end that a turn or a scroll reached stays the place of a new layout, until the next
//! turn, scroll, or jump.

use std::sync::Arc;
use std::time::Instant;

use ryn_api::reading_place::percent_at;
use ryn_api::{BookId, LibraryId, ReaderBook, ReaderSettings, ReadingPosition, ReadingView};

use crate::reader::geometry::{self, Geometry};
use crate::reader::layout::{ChapterLayout, Fragment, FragmentFont, Line, Measure, Page, Spacing};
use crate::reader::model::{LayoutKey, ReaderModel};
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

/// A frame of the front end at rest with `geometry`: the layouts, and then the position that
/// it stores (`crates/ryn-ui/src/reader/mod.rs`: `prepare_geometry`, then `settle_place`).
fn frame(model: &mut ReaderModel, geometry: Geometry) -> Option<ReadingPosition> {
    model.pages.geometry = Some(geometry);
    if geometry.scroll {
        model.update_column(geometry, &NoMeasure);
    } else {
        model.update_spread_layouts(geometry, &NoMeasure);
    }
    assert!(
        model.place.target.is_none(),
        "the place of the frame is found"
    );
    if !model.settle(geometry.scroll) {
        return None;
    }
    model
        .save_position_request()
        .map(|request| request.position)
}

/// A book in the view Pages that a turn read to its end: two pages show.
fn read_to_the_end(geometry: Geometry) -> ReaderModel {
    assert_eq!(geometry.pages, 2);
    let mut model = model(ReaderSettings::default(), 100.0);
    model.pages.geometry = Some(geometry);
    model.go_to(1, 0);
    frame(&mut model, geometry);
    turn(&mut model, Direction::Forward);
    assert_eq!(model.percent(), 100);
    assert_eq!(stored_percent(&mut model), 100);
    assert_eq!(frame(&mut model, geometry), None);
    model
}

/// The close of the book stores no other place than the end of the text.
fn assert_closes_at_the_end(model: &mut ReaderModel) {
    if let Some(place) = model.close_request().position {
        assert_eq!((place.chapter.as_str(), place.offset), ("c1.xhtml", 40));
    }
}

/// Before the fix, the contents panel, which shows one page, stored the start of the left
/// page over the end of the book: the book was no longer read.
#[test]
fn the_contents_panel_at_the_end_of_the_book_keeps_the_book_read() {
    let settings = ReaderSettings::default();
    let two = geometry::geometry(1280.0, 700.0, &settings, false);
    let one = geometry::geometry(1280.0, 700.0, &settings, true);
    assert_eq!(one.pages, 1);
    let mut model = read_to_the_end(two);
    assert_eq!(frame(&mut model, one), None, "a place over the end");
    assert_eq!(model.percent(), 100);
    assert_eq!(model.percent_share(), 1.0);
    // The page that shows stays.
    assert_eq!(model.current_offset(), Some(20));
    assert_closes_at_the_end(&mut model);
    // A turn back leaves the end.
    turn(&mut model, Direction::Backward);
    assert!(model.percent() < 100);
    assert!(stored_percent(&mut model) < 100);
}

#[test]
fn a_larger_font_at_the_end_of_the_book_keeps_the_book_read() {
    let settings = ReaderSettings::default();
    let two = geometry::geometry(1280.0, 700.0, &settings, false);
    let mut model = read_to_the_end(two);
    model.use_settings(ReaderSettings {
        font_size: Some(24.0),
        ..settings
    });
    // The larger text: the last chapter has eight pages of five characters.
    let small = layout(80, 100.0);
    let pages = small.pages.iter().map(|page| {
        let mut page = Page::clone(page);
        (page.start, page.end) = (page.start / 2, page.end / 2);
        page.lines.clear();
        Arc::new(page)
    });
    let large = Arc::new(ChapterLayout {
        pages: pages.collect(),
        complete: true,
    });
    model.pages.layouts.insert(1, large);
    assert_eq!(frame(&mut model, two), None, "a place over the end");
    assert_eq!(model.current_offset(), Some(20));
    assert!(!model.at_last_spread());
    assert_eq!(model.percent(), 100);
    assert_closes_at_the_end(&mut model);
    // A jump leaves the end.
    model.go_to(1, 0);
    assert!(frame(&mut model, two).is_some());
    assert!(model.percent() < 100);
}

/// In the view Scroll, the page at the top of the view can be in an earlier chapter than the
/// end of the book. Before the fix, a larger text there stored the end of that chapter.
#[test]
fn a_larger_font_at_the_end_of_the_column_keeps_the_book_read() {
    let settings = ReaderSettings {
        view: ReadingView::Scroll,
        ..ReaderSettings::default()
    };
    let geometry = scroll_geometry();
    let mut model = model(settings, 100.0);
    frame(&mut model, geometry);
    while model.scroll_by(400.0) {
        model.update_column(geometry, &NoMeasure);
    }
    let end = frame(&mut model, geometry).expect("the end of the book");
    assert_eq!((end.chapter.as_str(), end.offset), ("c1.xhtml", 40));
    assert_eq!(
        model.place.spread.chapter, 0,
        "the top is in the chapter before"
    );
    model.use_settings(ReaderSettings {
        font_size: Some(24.0),
        ..settings
    });
    model.pages.layouts.insert(0, layout(100, 300.0));
    model.pages.layouts.insert(1, layout(40, 300.0));
    assert_eq!(frame(&mut model, geometry), None, "a place over the end");
    assert!(!model.at_last_spread());
    assert_eq!(model.percent(), 100);
    // A scroll back leaves the end.
    assert!(model.scroll_by(-400.0));
    assert!(model.percent() < 100);
}

/// The layout key of a text of `font_size` points.
fn key(font_size: f32) -> LayoutKey {
    LayoutKey {
        width: 464.0,
        height: 600.0,
        family: "Literata",
        font_size,
        line_spacing: 1.5,
        spacing: Spacing {
            letter: 0.0,
            word: 0.0,
        },
        fonts: 0,
    }
}

/// A smaller text can show the last spread without a turn. The larger text shows the earlier
/// spread again: the book is not read to its end, and the turn that reaches the end stores it.
#[test]
fn a_smaller_text_and_back_does_not_read_the_book_to_its_end() {
    let settings = ReaderSettings::default();
    let two = geometry::geometry(1280.0, 700.0, &settings, false);
    let mut model = model(settings, 100.0);
    model.pages.geometry = Some(two);
    model.pages.layout_key = Some(key(19.0));
    model.place.spread.page = 8;
    turn(&mut model, Direction::Forward);
    assert_eq!(
        (model.place.spread.chapter, model.place.spread.page),
        (1, 0)
    );
    let first = frame(&mut model, two).expect("the start of the last chapter");
    assert_eq!((first.chapter.as_str(), first.offset), ("c1.xhtml", 0));
    // The smaller text: the last chapter is one page.
    model.use_layout_key(key(12.0));
    let mut whole = Page::clone(&layout(10, 100.0).pages[0]);
    whole.end = 40;
    let small = Arc::new(ChapterLayout {
        pages: vec![Arc::new(whole)],
        complete: true,
    });
    model.pages.layouts.insert(1, small);
    frame(&mut model, two);
    assert!(model.at_last_spread());
    model.use_layout_key(key(19.0));
    model.pages.layouts.insert(1, layout(40, 100.0));
    frame(&mut model, two);
    assert!(model.percent() < 100, "no turn reached the end");
    turn(&mut model, Direction::Forward);
    assert_eq!(stored_percent(&mut model), 100, "the turn reached the end");
}

/// The contents panel closes and opens on the page before the last page.
#[test]
fn the_contents_panel_before_the_last_page_does_not_read_the_book_to_its_end() {
    let settings = ReaderSettings::default();
    let two = geometry::geometry(1280.0, 700.0, &settings, false);
    let one = geometry::geometry(1280.0, 700.0, &settings, true);
    let mut model = model(settings, 100.0);
    model.go_to(1, 10);
    frame(&mut model, one);
    turn(&mut model, Direction::Forward);
    assert_eq!(model.current_offset(), Some(20));
    let percent = model.percent();
    assert!(percent < 100);
    frame(&mut model, one);
    frame(&mut model, two);
    assert!(model.at_last_spread());
    frame(&mut model, one);
    assert_eq!(model.percent(), percent);
}

/// The last chapter arrives after the turn that went to it, and it is one spread.
#[test]
fn a_last_chapter_that_arrives_after_the_turn_is_the_end_of_the_book() {
    let settings = ReaderSettings::default();
    let two = geometry::geometry(1280.0, 700.0, &settings, false);
    let one = geometry::geometry(1280.0, 700.0, &settings, true);
    let mut model = model(settings, 100.0);
    model.pages.geometry = Some(two);
    model.pages.layouts.remove(&1);
    model.place.spread.page = 8;
    turn(&mut model, Direction::Forward);
    assert_eq!(frame(&mut model, two), None, "the chapter did not arrive");
    model.pages.layouts.insert(1, layout(20, 100.0));
    let end = frame(&mut model, two).expect("the end of the book");
    assert_eq!((end.chapter.as_str(), end.offset), ("c1.xhtml", 20));
    assert_eq!(frame(&mut model, one), None, "a place over the end");
    assert_eq!(model.percent(), 100);
}
