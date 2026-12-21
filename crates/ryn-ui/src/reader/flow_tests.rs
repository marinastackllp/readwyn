use std::collections::HashMap;
use std::sync::Arc;

use ryn_view::reader::flow::{Column, EDGE_BAND, EDGE_MAX_SPEED, EDGE_SPEED, page_step};
use ryn_view::reader::layout::{Fragment, FragmentFont, Line, Page};

use super::*;

/// A page of `lines` lines of 30 px and 10 characters, from `start`.
fn page(start: u32, lines: u32) -> Arc<Page> {
    let line = |n: u32| Line {
        top: n as f32 * 30.0,
        height: 30.0,
        baseline: 24.0,
        fragments: vec![Fragment {
            text: "0123456789".into(),
            start: start + n * 10,
            x: 0.0,
            width: 100.0,
            size: 19.0,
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
    };
    Arc::new(Page {
        lines: (0..lines).map(line).collect(),
        start,
        end: start + lines * 10,
        height: lines as f32 * 30.0,
        ..Page::default()
    })
}

/// A chapter of `pages` pages of 10 lines (300 px).
fn chapter(pages: u32, complete: bool) -> Arc<ChapterLayout> {
    Arc::new(ChapterLayout {
        pages: (0..pages).map(|n| page(n * 100, 10)).collect(),
        complete,
    })
}

fn book(chapters: &[(u32, Arc<ChapterLayout>)]) -> HashMap<u32, Arc<ChapterLayout>> {
    chapters.iter().cloned().collect()
}

const HEADS: [f32; 4] = [40.0, 40.0, 62.0, 40.0];

fn place(chapter: u32, page: usize, y: f32) -> Place {
    Place { chapter, page, y }
}

#[test]
fn the_place_moves_across_pages_and_chapters() {
    let layouts = book(&[(1, chapter(2, true)), (2, chapter(2, true))]);
    let column = Column {
        layouts: &layouts,
        heads: &HEADS,
    };
    // Page 0 of chapter 1 is 340 px with the space above it.
    let at = column.moved(place(1, 0, 0.0), 100.0, 200.0);
    assert_eq!(at, place(1, 0, 100.0));
    let at = column.moved(at, 300.0, 200.0);
    assert_eq!(at, place(1, 1, 60.0));
    // Past the end of the chapter: page 0 of chapter 2 has 62 px above its text.
    let at = column.moved(at, 300.0, 200.0);
    assert_eq!(at, place(2, 0, 60.0));
    let back = column.moved(at, -600.0, 200.0);
    assert_eq!(back, place(1, 0, 100.0));
}

#[test]
fn the_place_stops_at_what_is_laid_out() {
    // Chapter 1 is laid out in part, so the column ends with its pages, and no chapter
    // above it shows: its pages are not known.
    let layouts = book(&[(0, chapter(4, false)), (1, chapter(2, false))]);
    let column = Column {
        layouts: &layouts,
        heads: &HEADS,
    };
    let top = column.moved(place(1, 0, 10.0), -500.0, 200.0);
    assert_eq!(top, place(1, 0, 0.0));
    let bottom = column.moved(place(1, 0, 0.0), 5000.0, 200.0);
    // 640 px of pages less the view.
    assert_eq!(bottom, place(1, 1, 100.0));
    // A column that is not full does not move up: its text comes.
    let short = column.moved(place(1, 1, 250.0), 100.0, 200.0);
    assert_eq!(short, place(1, 1, 250.0));
}

#[test]
fn the_view_stays_full_at_the_end_of_the_book() {
    let layouts = book(&[(2, chapter(1, true)), (3, chapter(2, true))]);
    let column = Column {
        layouts: &layouts,
        heads: &HEADS,
    };
    assert!(!column.at_end(place(3, 0, 0.0), 200.0));
    // Page 1 is 300 px, with 40 px under the book.
    let end = column.moved(place(3, 0, 0.0), 5000.0, 200.0);
    assert_eq!(end, place(3, 1, 140.0));
    assert!(column.at_end(end, 200.0));
    assert!(!column.at_end(column.moved(end, -10.0, 200.0), 200.0));
    assert_eq!(column.filled(place(3, 1, 300.0), 200.0), end);
    assert_eq!(column.filled(end, 200.0), end);
    assert_eq!(column.filled(end, 500.0), place(3, 0, 180.0));
}

#[test]
fn the_view_shows_the_pages_that_touch_it() {
    let layouts = book(&[(1, chapter(2, true)), (2, chapter(2, true))]);
    let column = Column {
        layouts: &layouts,
        heads: &HEADS,
    };
    let strips = column.shown(place(1, 1, 250.0), 400.0, 0.0);
    let tops: Vec<_> = strips
        .iter()
        .map(|s| (s.chapter, s.page, s.top, s.head))
        .collect();
    assert_eq!(
        tops,
        vec![(1, 1, -250.0, 0.0), (2, 0, 50.0, 62.0)],
        "the view ends in the first page of the next chapter"
    );
    assert_eq!(strips[1].text_top(), 112.0);
    let more = column.shown(place(1, 1, 50.0), 400.0, 100.0);
    let pages: Vec<_> = more.iter().map(|s| (s.chapter, s.page)).collect();
    assert_eq!(pages, vec![(1, 0), (1, 1), (2, 0)]);
}

#[test]
fn a_place_and_its_offset_agree() {
    let layouts = book(&[(0, chapter(3, true)), (1, chapter(3, true))]);
    let column = Column {
        layouts: &layouts,
        heads: &HEADS,
    };
    // The second page, its third line, at the top of the view.
    let place_of = column.place_of(1, 120).unwrap();
    assert_eq!(place_of, place(1, 1, 60.0));
    assert_eq!(column.offset(place_of), Some(120));
    let inside = column.place_of(1, 125).unwrap();
    assert_eq!(column.offset(inside), Some(120));
    let first = column.place_of(1, 0).unwrap();
    assert_eq!(first, place(1, 0, 0.0));
    assert_eq!(column.offset(first), Some(0));
    let top = column.place_of(1, 100).unwrap();
    assert_eq!(top, place(1, 1, 0.0));
    assert_eq!(column.offset(top), Some(100));
    // A line that the top of the view cuts is above the place.
    assert_eq!(column.offset(place(1, 1, 70.0)), Some(130));
}

#[test]
fn an_offset_stays_in_its_chapter_at_the_end_of_it() {
    let layouts = book(&[(0, chapter(1, true)), (1, chapter(1, true))]);
    let column = Column {
        layouts: &layouts,
        heads: &HEADS,
    };
    // The top of the view is under the last line of the chapter.
    assert_eq!(column.offset(place(0, 0, 339.0)), Some(100));
}

#[test]
fn the_speed_of_a_drag_grows_with_the_distance_past_the_edge() {
    assert_eq!(edge_speed(300.0, 600.0), 0.0);
    assert_eq!(edge_speed(EDGE_BAND + 1.0, 600.0), 0.0);
    assert_eq!(edge_speed(EDGE_BAND, 600.0), -EDGE_SPEED);
    assert_eq!(edge_speed(600.0 - EDGE_BAND, 600.0), EDGE_SPEED);
    assert!(edge_speed(0.0, 600.0) < -EDGE_SPEED, "at the edge");
    assert!(edge_speed(640.0, 600.0) > edge_speed(620.0, 600.0));
    assert!(edge_speed(-40.0, 600.0) < edge_speed(-20.0, 600.0));
    assert_eq!(edge_speed(5000.0, 600.0), EDGE_MAX_SPEED);
    assert_eq!(edge_speed(-5000.0, 600.0), -EDGE_MAX_SPEED);
}

#[test]
fn a_move_of_a_drag_stays_in_its_chapter() {
    let layouts = book(&[
        (0, chapter(2, true)),
        (1, chapter(2, true)),
        (2, chapter(2, false)),
    ]);
    let column = Column {
        layouts: &layouts,
        heads: &HEADS,
    };
    let within = |at, chapter, dy| column.within_chapter(at, chapter, dy, 200.0);
    // Chapter 1 is 640 px with the space above it.
    assert_eq!(within(place(1, 0, 100.0), 1, 50.0), 50.0);
    assert_eq!(within(place(1, 1, 80.0), 1, 50.0), 20.0, "its end");
    assert_eq!(within(place(1, 1, 100.0), 1, 50.0), 0.0);
    assert_eq!(within(place(1, 0, 100.0), 1, -50.0), -50.0);
    assert_eq!(within(place(1, 1, 10.0), 1, -500.0), -350.0, "its start");
    assert_eq!(within(place(1, 0, 0.0), 1, -50.0), 0.0);
    // The chapter stands under the top of the view: its start shows.
    assert_eq!(within(place(0, 1, 250.0), 1, -50.0), 0.0);
    // Its end shows.
    assert_eq!(within(place(0, 1, 250.0), 0, 50.0), 0.0);
    // Its end is under the view, across the page at the top of the view.
    assert_eq!(within(place(0, 0, 0.0), 1, 2000.0), 1080.0);
    // The chapter stands above the view.
    assert_eq!(within(place(2, 0, 10.0), 1, 50.0), 0.0);
    assert_eq!(within(place(2, 0, 10.0), 1, -50.0), -50.0);
    // Its end is not laid out.
    assert_eq!(within(place(2, 1, 100.0), 2, 50.0), 50.0);
}

#[test]
fn a_page_key_keeps_two_lines_in_view() {
    assert_eq!(page_step(694.0, 30.0), 634.0);
    assert_eq!(page_step(40.0, 30.0), 30.0);
}
