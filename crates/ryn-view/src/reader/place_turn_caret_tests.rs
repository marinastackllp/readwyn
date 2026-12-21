//! The caret of the screen reader at a page turn (`docs/ui/accessibility.md`, "Continuous
//! reading"): a turn moves it to the start of the spread that comes, and a turn that the
//! front end asks to keep it (← or → on Linux) leaves it in place. Orca says one character
//! for the caret move after ← or →: a stray letter after each turn.

use super::*;
use crate::reader::layout::{ChapterLayout, Page};
use ryn_api::ReaderBook;
use std::sync::Arc;

fn model() -> ReaderModel {
    let book = ReaderBook {
        book: BookId(7),
        title: "A book".into(),
        chapters: vec!["c0.xhtml".into(), "c1.xhtml".into()],
        chapter_lengths: vec![100, 100],
        toc: vec![],
        position: None,
        language: None,
        bookmarks: vec![],
        opened_from_device: None,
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
    model.pages.layouts.insert(
        0,
        Arc::new(ChapterLayout {
            pages: (0..10).map(page).collect(),
            complete: true,
        }),
    );
    model.place.target = None;
    model
}

fn spread(page: usize) -> SpreadRef {
    SpreadRef { chapter: 0, page }
}

#[test]
fn a_turn_moves_the_caret_to_the_start_of_the_spread_that_comes() {
    let mut model = model();
    model.place.spread = spread(2);
    model.place.a11y_caret = Some((0, 24));
    model.begin_turn(spread(3), Direction::Forward, Instant::now());
    assert_eq!(model.place.a11y_caret, Some((0, 30)));
}

#[test]
fn a_turn_that_keeps_the_caret_leaves_it_in_the_spread_that_left() {
    let mut model = model();
    model.place.spread = spread(2);
    model.place.a11y_caret = Some((0, 24));
    model.begin_turn_with(spread(3), Direction::Forward, Instant::now(), false);
    model.finish_turn();
    assert_eq!(model.place.spread, spread(3));
    assert_eq!(
        model.place.a11y_caret,
        Some((0, 24)),
        "the caret stays: a move would be a stray letter of Orca"
    );
}

#[test]
fn a_turn_that_keeps_the_caret_pins_a_caret_at_the_start_of_the_spread_that_left() {
    // Without a caret, the document puts it at the start of the spread that shows: the
    // turn pins it at the start of the spread that leaves, so that it does not move.
    let mut model = model();
    model.place.spread = spread(2);
    model.place.a11y_caret = None;
    model.begin_turn_with(spread(1), Direction::Backward, Instant::now(), false);
    assert_eq!(model.place.a11y_caret, Some((0, 20)));
}
