use super::*;
use crate::reader::layout::{ChapterLayout, Page, tests::FakeMeasure};
use crate::reader::turn::Direction;
use ryn_api::ReaderBook;
use std::sync::Arc;
use std::time::Instant;

fn book(chapters: usize) -> ReaderBook {
    ReaderBook {
        opened_from_device: None,
        book: BookId(7),
        title: "A book".into(),
        chapters: (0..chapters).map(|c| format!("c{c}.xhtml")).collect(),
        chapter_lengths: vec![100; chapters],
        toc: vec![],
        position: None,
        language: None,
        bookmarks: vec![],
    }
}

fn model(chapters: usize) -> ReaderModel {
    ReaderModel::new(
        Source::Library(LibraryId("a".into())),
        book(chapters),
        ReaderSettings::default(),
    )
}

fn layout(pages: usize, complete: bool) -> Arc<ChapterLayout> {
    let page = |p: u32| {
        Arc::new(Page {
            lines: vec![],
            images: vec![],
            rules: vec![],
            marks: Vec::new(),
            start: p * 10,
            end: (p + 1) * 10,
            height: 100.0,
        })
    };
    Arc::new(ChapterLayout {
        pages: (0..pages as u32).map(page).collect(),
        complete,
    })
}

fn spread(chapter: u32, page: usize) -> SpreadRef {
    SpreadRef { chapter, page }
}

#[test]
fn a_forward_turn_after_a_back_turn_into_an_unloaded_chapter_does_not_overflow() {
    let mut model = model(2);
    model.place.spread = spread(1, 0);
    let back = model
        .turn_destination(Direction::Backward, None)
        .expect("the chapter before");
    assert_eq!(back, spread(0, usize::MAX));
    model.begin_turn(back, Direction::Backward, Instant::now());
    assert!(model.finish_turn());
    assert_eq!(model.place.spread, spread(0, usize::MAX));
    let measure: &dyn Measure = &FakeMeasure;
    assert_eq!(
        model.turn_destination(Direction::Forward, Some(measure)),
        None
    );
    assert_eq!(
        model.turn_destination(Direction::Backward, Some(measure)),
        None
    );
    assert_eq!(model.place.spread, spread(0, usize::MAX));
}

#[test]
fn the_unresolved_last_spread_of_a_chapter_laid_out_in_part_has_no_next_spread() {
    let mut model = model(2);
    model.pages.layouts.insert(0, layout(3, false));
    model.place.spread = spread(0, usize::MAX);
    assert_eq!(model.next_spread(), None);
    assert_eq!(model.previous_spread(), None);
    assert_eq!(model.turn_destination(Direction::Forward, None), None);
    assert_eq!(model.place.spread, spread(0, usize::MAX));
}

#[test]
fn a_turn_from_the_unresolved_last_spread_of_a_laid_out_chapter_resolves_it_first() {
    let mut model = model(2);
    model.pages.layouts.insert(0, layout(3, true));
    model.place.spread = spread(0, usize::MAX);
    assert_eq!(
        model.turn_destination(Direction::Forward, None),
        Some(spread(1, 0))
    );
    assert_eq!(model.place.spread, spread(0, 2));
    model.place.spread = spread(0, usize::MAX);
    assert_eq!(
        model.turn_destination(Direction::Backward, None),
        Some(spread(0, 1))
    );
}

#[test]
fn the_unresolved_last_spread_of_the_last_chapter_is_at_the_end_of_the_book() {
    let mut model = model(1);
    model.pages.layouts.insert(0, layout(3, true));
    model.place.spread = spread(0, usize::MAX);
    assert!(model.at_last_spread());
}

#[test]
fn the_unresolved_last_spread_of_a_chapter_laid_out_in_part_has_no_page_number() {
    let mut model = model(2);
    model.pages.layouts.insert(0, layout(3, false));
    model.place.spread = spread(0, usize::MAX);
    assert_eq!(model.current_page(), None);
}
