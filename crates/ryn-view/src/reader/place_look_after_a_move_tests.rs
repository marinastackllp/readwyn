use super::jump_before_a_frame_tests::{
    ENDS, Stored, VIEWS, at, at_quit, geometry_of, place, reading,
};
use std::sync::Arc;

use super::jump_to_the_end_tests::{frame, layout, model, turn};
use super::*;
use crate::reader::layout::{ChapterLayout, Page};

pub(super) type Move = fn(&mut ReaderModel);

fn begin_turn(model: &mut ReaderModel, direction: Direction) {
    let to = model
        .turn_destination(direction, None)
        .expect("a spread to turn to");
    model.doc.settings.page_turn = PageTurn::Slide;
    assert!(!model.begin_turn(to, direction, Instant::now()));
}

pub(super) const MOVES: [(&str, ReadingView, Move, u32); 6] = [
    ("a jump", ReadingView::Pages, |m| m.go_to(0, 60), 60),
    (
        "a page turn",
        ReadingView::Pages,
        |m| turn(m, Direction::Forward),
        40,
    ),
    (
        "a page turn that still runs",
        ReadingView::Pages,
        |m| begin_turn(m, Direction::Forward),
        40,
    ),
    (
        "a page turn back that still runs",
        ReadingView::Pages,
        |m| begin_turn(m, Direction::Backward),
        0,
    ),
    ("a jump", ReadingView::Scroll, |m| m.go_to(0, 45), 45),
    (
        "a scroll",
        ReadingView::Scroll,
        |m| assert!(m.scroll_by(300.0)),
        30,
    ),
];

pub(super) fn look(model: &mut ReaderModel, chapter: u32, offset: u32) -> Stored {
    let kept = model.keep_place(KeptFor::Look, chapter, offset);
    model.go_to(chapter, offset);
    place(kept.save.map(|save| save.position))
}

fn end_store(model: &mut ReaderModel) {
    let position = model.place.unstored.clone().expect("a store that runs");
    model.position_stored(&position);
}

#[test]
fn a_look_soon_after_a_move_stores_the_place_of_the_move() {
    for (what, view, moves, to) in MOVES {
        let place = at("c0.xhtml", to);
        for end in ENDS {
            for frames in [0, 1] {
                let mut model = reading(view);
                moves(&mut model);
                look(&mut model, 1, 5);
                for _ in 0..frames {
                    assert_eq!(frame(&mut model, geometry_of(view)), None, "{what}");
                }
                assert_eq!(
                    model.place.back_to,
                    Some((0, to).into()),
                    "{view:?}: {what}"
                );
                let stored = end(&mut model);
                assert_eq!(stored, place, "{view:?}: {what}, {frames} frames");
            }
            let mut model = reading(view);
            moves(&mut model);
            assert_eq!(look(&mut model, 1, 5), place, "{view:?}: {what}");
            end_store(&mut model);
            assert_eq!(end(&mut model), None, "{view:?}: {what} is stored once");
        }
    }
}

#[test]
fn a_look_without_a_move_stores_nothing() {
    for view in VIEWS {
        for end in ENDS {
            let mut model = reading(view);
            assert_eq!(look(&mut model, 1, 5), None, "{view:?}");
            assert_eq!(end(&mut model), None, "{view:?}");
        }
    }
}

fn opened(view: ReadingView, stored: Stored) -> ReaderModel {
    let settings = ReaderSettings {
        view,
        ..ReaderSettings::default()
    };
    let position = stored.map(|(chapter, offset)| ReadingPosition::new(chapter, offset));
    let ReaderDoc { source, book, .. } = model(settings, 300.0).doc;
    let book = ryn_api::ReaderBook { position, ..book };
    ReaderModel::new(source, book, settings)
}

#[test]
fn a_look_in_a_book_that_just_opened_stores_nothing() {
    for view in VIEWS {
        for stored in [None, at("c0.xhtml", 45)] {
            let mut model = opened(view, stored);
            assert_eq!(look(&mut model, 1, 5), None, "{view:?}");
            assert_eq!(at_quit(&mut model), None, "{view:?}");
        }
    }
}

#[test]
fn a_look_in_private_reading_stores_nothing() {
    for (what, view, moves, _) in MOVES {
        let mut model = reading(view);
        model.doc.private = true;
        moves(&mut model);
        assert_eq!(look(&mut model, 1, 5), None, "{view:?}: {what}");
        assert_eq!(at_quit(&mut model), None, "{view:?}: {what}");
    }
}

#[test]
fn a_second_look_keeps_the_place_of_the_first() {
    for (what, view, moves, to) in MOVES {
        let mut model = reading(view);
        moves(&mut model);
        look(&mut model, 1, 5);
        frame(&mut model, geometry_of(view));
        assert_eq!(look(&mut model, 1, 25), None, "{view:?}: {what}");
        assert_eq!(
            model.place.back_to,
            Some((0, to).into()),
            "{view:?}: {what}"
        );
        assert_eq!(at_quit(&mut model), at("c0.xhtml", to), "{view:?}: {what}");
    }
}

#[test]
fn a_page_turn_during_a_look_stores_nothing() {
    let mut model = reading(ReadingView::Pages);
    turn(&mut model, Direction::Forward);
    look(&mut model, 1, 5);
    end_store(&mut model);
    frame(&mut model, geometry_of(ReadingView::Pages));
    begin_turn(&mut model, Direction::Forward);
    assert_eq!(look(&mut model, 0, 5), None);
    assert_eq!(model.place.back_to, Some((0, 40).into()));
    assert_eq!(at_quit(&mut model), None);
}

#[test]
fn a_look_soon_after_a_jump_with_a_way_back_stores_the_place_of_the_jump() {
    for view in VIEWS {
        let mut model = reading(view);
        assert!(model.keep_place(KeptFor::Jump, 0, 60).save.is_none());
        model.go_to(0, 60);
        assert_eq!(look(&mut model, 1, 5), at("c0.xhtml", 60), "{view:?}");
        assert_eq!(model.place.back_to, Some((0, 60).into()), "{view:?}");
        assert_eq!(at_quit(&mut model), at("c0.xhtml", 60), "{view:?}");
    }
}

#[test]
fn the_end_of_a_look_stores_the_new_place_after_the_kept_place() {
    for (what, view, moves, to) in MOVES {
        let mut model = reading(view);
        moves(&mut model);
        assert!(!model.place.stay_here(), "no place is kept");
        look(&mut model, 1, 5);
        frame(&mut model, geometry_of(view));
        let shown = model.spread_position();
        assert!(model.place.stay_here());
        let stored = frame(&mut model, geometry_of(view));
        assert_eq!(stored, shown, "{view:?}: {what}");
        assert_eq!(at_quit(&mut model), place(shown), "{view:?}: {what}");

        let mut model = reading(view);
        moves(&mut model);
        look(&mut model, 1, 5);
        frame(&mut model, geometry_of(view));
        let back = model.place.back_to.take().expect("a kept place");
        let (chapter, offset) = back.text_place();
        model.go_to(chapter, offset);
        assert_eq!(frame(&mut model, geometry_of(view)), None, "{what}");
        assert_eq!(at_quit(&mut model), at("c0.xhtml", to), "{view:?}: {what}");
    }
}

#[test]
fn a_look_at_the_page_of_a_turn_that_still_runs_keeps_no_place() {
    let mut model = reading(ReadingView::Pages);
    begin_turn(&mut model, Direction::Forward);
    look(&mut model, 0, 45);
    assert_eq!(model.place.back_to, None);
    assert_eq!(at_quit(&mut model), at("c0.xhtml", 40));
}

#[test]
fn a_look_at_the_last_page_soon_after_the_turn_to_it_stores_the_end_of_the_book() {
    for finish in [true, false] {
        let mut model = reading(ReadingView::Pages);
        model.go_to(1, 5);
        frame(&mut model, geometry_of(ReadingView::Pages));
        begin_turn(&mut model, Direction::Forward);
        if finish {
            model.finish_turn();
        }
        assert_eq!(look(&mut model, 1, 25), at("c1.xhtml", 40), "{finish}");
    }
}

#[test]
fn a_look_soon_after_a_turn_into_a_chapter_without_a_layout_stores_its_start() {
    for finish in [true, false] {
        let mut model = reading(ReadingView::Pages);
        model.go_to(0, 85);
        frame(&mut model, geometry_of(ReadingView::Pages));
        model.pages.layouts.remove(&1);
        begin_turn(&mut model, Direction::Forward);
        if finish {
            model.finish_turn();
        }
        let kept = model.keep_place(KeptFor::Look, 0, 5);
        assert!(kept.back.is_some(), "the reader says the kept place");
        assert_eq!(model.place.back_to, Some((1, 0).into()));
        model.go_to(0, 5);
        assert_eq!(at_quit(&mut model), at("c1.xhtml", 0), "{finish}");
    }
}

/// The chapter before the one that shows has no layout, or a layout of its first pages only.
fn before_chapter_1(view: ReadingView, first_pages: Option<u32>) -> ReaderModel {
    let mut model = reading(view);
    model.go_to(1, 5);
    let stored = frame(&mut model, geometry_of(view)).expect("the place in chapter 1");
    model.position_stored(&stored);
    model.pages.layouts.remove(&0);
    if let Some(pages) = first_pages {
        let mut part = ChapterLayout::clone(&layout(pages * 10, 300.0));
        part.complete = false;
        model.pages.layouts.insert(0, Arc::new(part));
    }
    model
}

fn turned_back(first_pages: Option<u32>, has_ended: bool) -> ReaderModel {
    let mut model = before_chapter_1(ReadingView::Pages, first_pages);
    begin_turn(&mut model, Direction::Backward);
    if has_ended {
        assert!(model.finish_turn());
        assert_eq!(model.place.spread.page, usize::MAX);
    }
    model
}

const TURNS_BACK: [(Option<u32>, bool); 4] = [
    (None, true),
    (None, false),
    (Some(3), true),
    (Some(3), false),
];

fn whole_layout_comes(model: &mut ReaderModel) {
    model.pages.layouts.insert(0, layout(100, 300.0));
}

#[test]
fn a_look_after_a_turn_back_before_the_layout_stores_the_end_of_the_chapter() {
    let pages = geometry_of(ReadingView::Pages);
    for (part, has_ended) in TURNS_BACK {
        for end in ENDS {
            for (frames, layout_comes) in [(0, false), (1, false), (1, true)] {
                let what = format!("{part:?}, {has_ended}, {frames}, {layout_comes}");
                let mut model = turned_back(part, has_ended);
                let kept = model.keep_place(KeptFor::Look, 1, 25);
                assert!(kept.back.is_some(), "{what}: the reader says it");
                let save = kept.save.map(|save| save.position);
                assert_eq!(place(save), at("c0.xhtml", 99), "{what}");
                model.go_to(1, 25);
                if layout_comes {
                    whole_layout_comes(&mut model);
                }
                for _ in 0..frames {
                    assert_eq!(frame(&mut model, pages), None, "{what}");
                    assert!(model.back_item().is_some(), "{what}: the way back");
                }
                assert_eq!(end(&mut model), at("c0.xhtml", 99), "{what}");
            }
        }
    }
}

#[test]
fn the_way_back_to_a_turn_before_the_layout_shows_the_last_page_of_the_chapter() {
    let picture = Page {
        start: 100,
        end: 100,
        ..Page::default()
    };
    for (part, has_ended) in TURNS_BACK {
        for (last_page, new_place) in [(None, None), (Some(picture.clone()), at("c0.xhtml", 100))] {
            for end in ENDS {
                let mut model = turned_back(part, has_ended);
                look(&mut model, 1, 25);
                frame(&mut model, geometry_of(ReadingView::Pages));
                end_store(&mut model);
                let back = model.place.back_to.take().expect("a kept place");
                let (chapter, offset) = back.text_place();
                model.go_to(chapter, offset);
                assert_eq!(end(&mut model), None, "the place is stored already");

                model.pages.closed = false;
                let mut whole = ChapterLayout::clone(&layout(100, 300.0));
                whole.pages.extend(last_page.clone().map(Arc::new));
                model.pages.layouts.insert(0, Arc::new(whole));
                let stored = frame(&mut model, geometry_of(ReadingView::Pages));
                assert_eq!(place(stored), new_place);
                let shown = new_place.clone().or(at("c0.xhtml", 99));
                assert_eq!(place(model.spread_position()), shown);
                assert!(model.next_spread().is_some_and(|next| next.chapter == 1));
            }
        }
    }
}

#[test]
fn a_second_look_after_a_turn_back_before_the_layout_keeps_the_first_place() {
    for (part, has_ended) in TURNS_BACK {
        let mut model = turned_back(part, has_ended);
        look(&mut model, 1, 25);
        frame(&mut model, geometry_of(ReadingView::Pages));
        end_store(&mut model);
        assert_eq!(look(&mut model, 1, 5), None);
        frame(&mut model, geometry_of(ReadingView::Pages));
        assert_eq!(model.place.back_to, Some((0, 100).into()));

        begin_turn(&mut model, Direction::Backward);
        model.finish_turn();
        model.settle_back();
        assert_eq!(
            model.place.back_to,
            Some((0, 100).into()),
            "no layout shows it"
        );
        assert_eq!(look(&mut model, 1, 25), None);
        assert_eq!(at_quit(&mut model), None);
    }
}

#[test]
fn a_look_into_the_chapter_of_a_turn_back_before_its_layout_keeps_the_end_of_the_chapter() {
    for (part, has_ended) in TURNS_BACK {
        let mut model = turned_back(part, has_ended);
        assert_eq!(look(&mut model, 0, 5), at("c0.xhtml", 99));
        assert_eq!(model.place.back_to, Some((0, 100).into()));
        whole_layout_comes(&mut model);
        assert_eq!(frame(&mut model, geometry_of(ReadingView::Pages)), None);
        assert_eq!(at_quit(&mut model), at("c0.xhtml", 99));
    }
}

#[test]
fn a_look_after_a_turn_back_into_a_chapter_without_text_stores_its_start() {
    let mut model = turned_back(None, true);
    model.doc.book.chapter_lengths[0] = 0;
    assert_eq!(look(&mut model, 1, 25), at("c0.xhtml", 0));
    assert_eq!(model.place.back_to, Some((0, 0).into()));
}

#[test]
fn a_look_after_a_turn_back_and_a_new_view_stores_the_end_of_the_chapter() {
    let mut model = turned_back(None, true);
    model.use_settings(ReaderSettings {
        view: ReadingView::Scroll,
        ..model.doc.settings
    });
    assert_eq!(look(&mut model, 1, 25), at("c0.xhtml", 99));
    assert_eq!(model.place.back_to, Some((0, 100).into()));
    assert_eq!(at_quit(&mut model), at("c0.xhtml", 99));
}

#[test]
fn a_look_after_a_scroll_back_to_a_chapter_without_a_layout_keeps_the_line_that_shows() {
    for part in [None, Some(3)] {
        let mut model = before_chapter_1(ReadingView::Scroll, part);
        model.scroll_by(-3000.0);
        let shown = model.current_offset().expect("a line that shows");
        assert_eq!(model.place.spread.chapter, 1);
        look(&mut model, 1, 25);
        assert_eq!(model.place.back_to, Some((1, shown).into()));
        assert_eq!(at_quit(&mut model), at("c1.xhtml", shown));
    }
}

#[test]
fn a_look_in_a_book_that_just_opened_at_the_end_of_a_chapter_stores_nothing() {
    for view in VIEWS {
        for offset in [99, 100] {
            for has_layout in [false, true] {
                let mut model = opened(view, at("c0.xhtml", offset));
                if has_layout {
                    model.pages.geometry = Some(geometry_of(view));
                    whole_layout_comes(&mut model);
                    model.pages.layouts.insert(1, layout(40, 300.0));
                }
                assert_eq!(look(&mut model, 1, 25), None, "{view:?}: {offset}");
                assert_eq!(model.place.back_to, Some((0, offset).into()), "{view:?}");
                assert_eq!(at_quit(&mut model), None, "{view:?}: {offset}");
            }
        }
    }
}

#[test]
fn a_jump_after_a_turn_back_before_the_layout_offers_the_way_back() {
    let mut model = turned_back(None, true);
    let kept = model.keep_place(KeptFor::Jump, 1, 25);
    assert!(kept.back.is_some() && kept.save.is_none());
    model.go_to(1, 25);
    let stored = frame(&mut model, geometry_of(ReadingView::Pages));
    assert_eq!(place(stored), at("c1.xhtml", 25));
    assert_eq!(model.place.back_to, Some((0, 100).into()));
}

#[test]
fn a_look_below_the_top_of_a_column_that_lost_its_layout_stores_no_wrong_line() {
    let mut model = before_chapter_1(ReadingView::Scroll, None);
    assert!(model.scroll_by(-50.0));
    assert!(model.place.spread.page == 0 && model.place.scroll_y > 0.0);
    model.pages.layouts.remove(&1);
    assert_eq!(look(&mut model, 0, 5), None);
    assert_eq!(at_quit(&mut model), None);
}
