use super::*;
use crate::reader::layout::{ChapterLayout, Page};
use crate::reader::model::{SpreadRef, Turn};
use crate::reader::source::Source;
use crate::reader::turn::Direction;
use ryn_api::{BookId, LibraryId, PageTurn, ReaderBook, ReaderSettings};
use std::sync::Arc;
use std::time::{Duration, Instant};

fn model(per: usize) -> ReaderModel {
    let book = ReaderBook {
        opened_from_device: None,
        book: BookId(7),
        title: "A book".into(),
        chapters: vec!["c0.xhtml".into(), "c1.xhtml".into()],
        chapter_lengths: vec![100, 100],
        toc: vec![],
        position: None,
        language: None,
        bookmarks: vec![],
    };
    let mut model = ReaderModel::new(
        Source::Library(LibraryId("a".into())),
        book,
        ReaderSettings::default(),
    );
    let page = |p: u32| {
        Arc::new(Page {
            lines: vec![],
            images: vec![],
            rules: vec![],
            start: p * 10,
            end: (p + 1) * 10,
            height: 100.0,
        })
    };
    let layout = ChapterLayout {
        pages: (0..10).map(page).collect(),
        complete: true,
    };
    model.pages.layouts.insert(0, Arc::new(layout));
    model.pages.geometry = Some(crate::reader::geometry::Geometry {
        pages: per,
        left: 0.0,
        page_width: 400.0,
        page_height: 600.0,
        margin_x: 40.0,
        margin_top: 40.0,
        margin_bottom: 40.0,
        head_top: 10.0,
        number_top: 570.0,
        turn_buttons: false,
        scroll: false,
        view_height: 600.0,
    });
    model.place.spread = SpreadRef {
        chapter: 0,
        page: 2,
    };
    model
}

fn shown(model: &ReaderModel) -> Vec<(u32, std::ops::Range<u32>)> {
    let per = model.pages.pages_per_spread();
    let first = model.place.spread.page as u32;
    vec![(0, first * 10..(first + per as u32) * 10)]
}

#[test]
fn a_run_key_gives_back_its_chapter_and_its_offset() {
    let key = run_key(3, 4_000_000_000);
    assert_eq!(run_place(key), (3, 4_000_000_000));
    assert_ne!(page_key(3, 0), run_key(3, 0));
    assert_ne!(page_key(3, 1), page_key(4, 1));
}

#[test]
fn each_chapter_has_a_document_key_of_its_own() {
    assert_ne!(document_key(3), document_key(4));
    assert_eq!(document_key(3), document_key(3));
    for page in [0, 1, 1000] {
        assert_ne!(document_key(3), page_key(3, page));
    }
    assert_ne!(document_key(3), run_key(3, 0));
}

#[test]
fn a_line_of_the_spread_needs_no_turn() {
    let model = model(2);
    assert_eq!(model.reach(0, 25, &shown(&model)), Reach::Shown);
    assert_eq!(model.reach(0, 39, &shown(&model)), Reach::Shown);
}

#[test]
fn a_line_of_the_next_spread_turns_forward_and_of_the_spread_before_back() {
    let model = model(2);
    assert_eq!(model.reach(0, 40, &shown(&model)), Reach::Next);
    assert_eq!(model.reach(0, 59, &shown(&model)), Reach::Next);
    assert_eq!(model.reach(0, 19, &shown(&model)), Reach::Previous);
    assert_eq!(model.reach(0, 0, &shown(&model)), Reach::Previous);
    let single = self::model(1);
    assert_eq!(single.reach(0, 30, &shown(&single)), Reach::Next);
    assert_eq!(single.reach(0, 40, &shown(&single)), Reach::Go);
}

#[test]
fn a_far_line_and_another_chapter_go_to_their_place() {
    let model = model(2);
    assert_eq!(model.reach(0, 75, &shown(&model)), Reach::Go);
    assert_eq!(model.reach(1, 5, &shown(&model)), Reach::Go);
}

#[test]
fn a_line_of_the_spread_that_a_turn_goes_to_needs_no_other_turn() {
    let mut model = model(2);
    model.place.turn = Some(Turn {
        from: model.place.spread,
        to: SpreadRef {
            chapter: 0,
            page: 4,
        },
        direction: Direction::Forward,
        kind: PageTurn::Slide,
        started: Instant::now(),
        duration: Duration::from_millis(300),
    });
    assert_eq!(model.reach(0, 45, &shown(&model)), Reach::Shown);
}

#[test]
fn the_view_scroll_goes_to_a_line_that_does_not_show() {
    let mut model = model(1);
    model.doc.settings.view = ryn_api::ReadingView::Scroll;
    assert_eq!(model.reach(0, 25, &shown(&model)), Reach::Shown);
    assert_eq!(model.reach(0, 35, &shown(&model)), Reach::Go);
}

#[test]
fn a_turn_that_the_screen_reader_asks_for_keeps_the_caret() {
    let mut model = model(2);
    // The caret is at the start of the spread until something moves it.
    assert_eq!(model.caret_after_reach(0, 45, false), Some((0, 20)));
    model.place.a11y_caret = Some((0, 23));
    assert_eq!(model.caret_after_reach(0, 45, false), Some((0, 23)));
    // A caret that the screen reader moves goes with it.
    assert_eq!(model.caret_after_reach(0, 45, true), Some((0, 45)));
}

#[test]
fn a_turn_or_a_jump_of_the_reader_puts_the_caret_at_the_start_of_the_spread() {
    let mut model = model(2);
    model.place.a11y_caret = Some((0, 23));
    let to = SpreadRef {
        chapter: 0,
        page: 4,
    };
    model.place.quiet_place = Some("Page 3 of 30, 6%".into());
    model.begin_turn(to, Direction::Forward, Instant::now());
    // The caret goes to the start of the spread that comes at once, not first to the start
    // of the spread that leaves.
    assert_eq!(model.place.a11y_caret, Some((0, 40)));
    assert_eq!(model.place.quiet_place, None);
    model.place.a11y_caret = Some((0, 23));
    model.place.quiet_place = Some("Page 3 of 30, 6%".into());
    model.go_to(0, 70);
    assert_eq!(model.place.a11y_caret, None);
    assert_eq!(model.place.quiet_place, None);
}

/// The description of a spread names the page of the caret on the right page, stays while
/// the page turns, and changes once to the new spread when the turn ends. A turn does not
/// first move the caret to the start of the spread that leaves.
#[test]
fn the_description_of_the_page_stays_while_a_page_turns() {
    let mut model = model(2);
    model.pages.counts.insert(1, 10);
    let before = model.document_place(&model.percent_text());
    assert!(before.starts_with("Pages 3 to 4 of 20, "), "{before}");
    model.place.a11y_caret = Some((0, 35));
    assert_eq!(model.caret_page(), Some(4));
    let with_caret = model.document_place(&model.percent_text());
    assert!(
        with_caret.starts_with(&before) && with_caret.ends_with("This line is on page 4."),
        "{with_caret}"
    );
    let to = SpreadRef {
        chapter: 0,
        page: 4,
    };
    model.begin_turn(to, Direction::Forward, Instant::now());
    assert_eq!(model.document_place(&model.percent_text()), with_caret);
    assert!(model.finish_turn());
    assert_eq!(model.place.a11y_caret, Some((0, 40)));
    assert_eq!(model.caret_page(), None, "the caret is on the first page");
    let after = model.document_place(&model.percent_text());
    assert!(after.starts_with("Pages 5 to 6 of 20, "), "{after}");
}

/// Say All of Orca ends at the end of the chapter and puts its caret there, after the last
/// character of the text. The end of the chapter, and a place past it, is on the last page:
/// otherwise the reader takes that place as one that does not show and jumps to the start
/// of the spread.
#[test]
fn the_end_of_the_chapter_shows_on_its_last_page() {
    let mut model = model(2);
    assert_eq!(model.chapter_end(0), Some(100));
    model.place.spread = SpreadRef {
        chapter: 0,
        page: 8,
    };
    assert_eq!(model.reach(0, 100, &shown(&model)), Reach::Shown);
    assert_eq!(model.reach(0, 103, &shown(&model)), Reach::Shown);
    // From the spread before, the end of the chapter is on the next spread.
    model.place.spread = SpreadRef {
        chapter: 0,
        page: 6,
    };
    assert_eq!(model.reach(0, 100, &shown(&model)), Reach::Next);
}
