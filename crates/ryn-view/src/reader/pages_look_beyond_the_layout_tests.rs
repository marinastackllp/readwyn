use std::time::Instant;

use super::new_layout_in_a_turn_tests::{frame, geometry, key, opened_with};
use super::*;
use crate::reader::layout::tests::FakeMeasure;
use crate::reader::model::KeptFor;
use crate::reader::turn::Direction;
use ryn_api::{PageTurn, ReadingView};

type Move = fn(&mut ReaderModel);

const PAGES: [usize; 2] = [1, 2];
const PARAGRAPHS: u32 = 70;
const LENGTH: u32 = PARAGRAPHS * 20;
const FAR: u32 = 1200;
const MATCHES: [u32; 3] = [FAR, LENGTH - 1, LENGTH];

fn turn(model: &mut ReaderModel, kind: PageTurn, has_ended: bool) {
    model.doc.settings.page_turn = kind;
    let to = model
        .turn_destination(Direction::Forward, Some(&FakeMeasure))
        .expect("a next spread");
    model.begin_turn(to, Direction::Forward, Instant::now());
    if has_ended {
        model.finish_turn();
    }
}

fn jump_beyond_the_layout(model: &mut ReaderModel) {
    assert!(!model.pages.layouts[&0].reaches(960));
    model.go_to(0, 960);
}

fn draw(model: &mut ReaderModel, view: ReadingView, pages: usize) {
    if view == ReadingView::Pages {
        frame(model, 60.0, pages);
        return;
    }
    let geometry = Geometry {
        scroll: true,
        ..geometry(1)
    };
    model.pages.geometry = Some(geometry);
    model.use_layout_key(LayoutKey {
        scroll: true,
        ..key(60.0)
    });
    model.update_column(geometry, &FakeMeasure);
}

fn frame_store(model: &mut ReaderModel, view: ReadingView, pages: usize) -> Option<u32> {
    draw(model, view, pages);
    model.settle_back();
    let settles = model.settle(view == ReadingView::Scroll);
    let request = settles.then(|| model.save_position_request()).flatten()?;
    model.position_stored(&request.position);
    Some(request.position.offset)
}

fn reading(view: ReadingView, pages: usize) -> ReaderModel {
    let mut model = opened_with(300 + pages as u64, PARAGRAPHS);
    model.doc.settings.view = view;
    assert_eq!(frame_store(&mut model, view, pages), Some(0));
    model
}

fn assert_keeps(view: ReadingView, pages: usize, what: &str, moves: Move) {
    let mut moved = reading(view, pages);
    moves(&mut moved);
    moved.finish_turn();
    // In the view Scroll, a rest on the page that settled last stores nothing.
    moved.place.settled_page = None;
    let place = frame_store(&mut moved, view, pages).expect("a move");
    for to in MATCHES {
        let what = format!("{view:?}, {pages} pages, {what}, a match at {to}");
        let mut model = reading(view, pages);
        moves(&mut model);
        assert!(!model.pages.layouts[&0].reaches(to), "{what}");
        let kept = model.keep_place(KeptFor::Look, 0, to);
        let saved = kept.save.expect("the place of the move").position;
        assert_eq!(saved.offset, place, "{what}");
        model.go_to(0, to);
        assert_eq!(frame_store(&mut model, view, pages), None, "{what}");
        assert_eq!(model.place.back_to, Some((0, saved.offset)), "{what}");
        let quit = model.place_at_end().map(|last| last.place.position);
        assert_eq!(quit, Some(saved), "{what}");
    }
}

#[test]
fn a_look_beyond_the_pages_that_are_laid_out_keeps_the_place_of_the_move() {
    for pages in PAGES {
        for (what, moves) in [
            (
                "a turn that runs",
                (|m| turn(m, PageTurn::Slide, false)) as Move,
            ),
            ("a turn that ended", |m| turn(m, PageTurn::Slide, true)),
            ("a turn without animation", |m| {
                turn(m, PageTurn::None, true)
            }),
            ("a jump to the last spread", |m| {
                let layout = &m.pages.layouts[&0];
                let last = m.pages.spread_start(layout.pages.len() - 1);
                m.go_to(0, layout.pages[last].start);
            }),
            ("a jump beyond the last page", jump_beyond_the_layout),
        ] {
            assert_keeps(ReadingView::Pages, pages, what, moves);
        }
    }
}

#[test]
fn a_look_beyond_the_column_that_is_laid_out_keeps_the_place_of_the_move() {
    for (what, moves) in [
        (
            "a scroll",
            (|m| assert!(m.scroll_by(60.0), "the column moves")) as Move,
        ),
        ("a jump", |m| m.go_to(0, 100)),
        ("a jump beyond the last line", jump_beyond_the_layout),
    ] {
        assert_keeps(ReadingView::Scroll, 1, what, moves);
    }
}

#[test]
fn the_last_page_of_a_part_of_a_layout_shows_no_place_beyond_it() {
    for view in [ReadingView::Pages, ReadingView::Scroll] {
        let mut model = reading(view, 1);
        let layout = model.pages.layouts[&0].clone();
        assert!(!layout.complete);
        model.place.spread.page = layout.pages.len() - 1;
        let last = layout.pages.last().expect("a page");
        assert!(model.spread_holds(0, last.start, 1), "{view:?}");
        assert!(!model.spread_holds(0, LENGTH, 1), "{view:?}");
        model.lay_out(0, Need::All, None, &FakeMeasure);
        model.place.spread.page = model.pages.layouts[&0].pages.len() - 1;
        assert!(model.spread_holds(0, LENGTH, 1), "{view:?}: the real end");
    }
}

#[test]
fn a_look_after_a_jump_to_the_end_of_the_chapter_keeps_its_last_place() {
    for view in [ReadingView::Pages, ReadingView::Scroll] {
        for to in [0, FAR] {
            let what = format!("{view:?}, a match at {to}");
            let mut model = reading(view, 1);
            model.go_to(0, LENGTH);
            let kept = model.keep_place(KeptFor::Look, 0, to);
            let saved = kept.save.expect("the place of the jump").position;
            assert_eq!(saved.offset, LENGTH - 1, "{what}");
            assert_eq!(model.place.back_to, Some((0, LENGTH)), "{what}");
            model.go_to(0, to);
            let quit = model.place_at_end().map(|last| last.place.position);
            assert_eq!(quit, Some(saved), "{what}");
        }
    }
}

#[test]
fn a_caret_beyond_the_new_layout_comes_to_the_pages_that_show() {
    let mut model = opened_with(9, 120);
    frame(&mut model, 60.0, 2);
    let caret = 120 * 20 - 5;
    model.place.a11y_caret = Some((0, caret));
    frame(&mut model, 100.0, 2);
    let layout = &model.pages.layouts[&0];
    assert!(!layout.reaches(caret), "the layout ends before the caret");
    assert_eq!(model.place.a11y_caret, Some((0, 0)));
}
