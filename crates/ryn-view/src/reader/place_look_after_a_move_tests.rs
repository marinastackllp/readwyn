use super::jump_before_a_frame_tests::{
    ENDS, Stored, VIEWS, at, at_quit, geometry_of, place, reading,
};
use super::jump_to_the_end_tests::{frame, model, turn};
use super::*;

type Move = fn(&mut ReaderModel);

fn begin_turn(model: &mut ReaderModel, direction: Direction) {
    let to = model
        .turn_destination(direction, None)
        .expect("a spread to turn to");
    model.doc.settings.page_turn = PageTurn::Slide;
    assert!(!model.begin_turn(to, direction, Instant::now()));
}

const MOVES: [(&str, ReadingView, Move, u32); 6] = [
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

fn look(model: &mut ReaderModel, chapter: u32, offset: u32) -> Stored {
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
                assert_eq!(model.place.back_to, Some((0, to)), "{view:?}: {what}");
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

#[test]
fn a_look_in_a_book_that_just_opened_stores_nothing() {
    for view in VIEWS {
        for stored in [None, at("c0.xhtml", 45)] {
            let position = stored.map(|(chapter, offset)| ReadingPosition { chapter, offset });
            let model = model(
                ReaderSettings {
                    view,
                    ..ReaderSettings::default()
                },
                300.0,
            );
            let book = ryn_api::ReaderBook {
                position,
                ..model.doc.book
            };
            let mut model = ReaderModel::new(model.doc.source, book, model.doc.settings);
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
        assert_eq!(model.place.back_to, Some((0, to)), "{view:?}: {what}");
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
    assert_eq!(model.place.back_to, Some((0, 40)));
    assert_eq!(at_quit(&mut model), None);
}

#[test]
fn a_look_soon_after_a_jump_with_a_way_back_stores_the_place_of_the_jump() {
    for view in VIEWS {
        let mut model = reading(view);
        assert!(model.keep_place(KeptFor::Jump, 0, 60).save.is_none());
        model.go_to(0, 60);
        assert_eq!(look(&mut model, 1, 5), at("c0.xhtml", 60), "{view:?}");
        assert_eq!(model.place.back_to, Some((0, 60)), "{view:?}");
        assert_eq!(at_quit(&mut model), at("c0.xhtml", 60), "{view:?}");
    }
}

#[test]
fn the_end_of_a_look_stores_the_new_place_after_the_kept_place() {
    for (what, view, moves, to) in MOVES {
        let mut model = reading(view);
        moves(&mut model);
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
        let (chapter, offset) = model.place.back_to.take().expect("a kept place");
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
        assert_eq!(model.place.back_to, Some((1, 0)));
        model.go_to(0, 5);
        assert_eq!(at_quit(&mut model), at("c1.xhtml", 0), "{finish}");
    }
}

#[test]
fn a_look_during_a_turn_back_into_a_chapter_without_a_layout_keeps_the_page_before_it() {
    let mut model = reading(ReadingView::Pages);
    model.go_to(1, 5);
    model.reach_target();
    model.pages.layouts.remove(&0);
    begin_turn(&mut model, Direction::Backward);
    assert_eq!(look(&mut model, 1, 25), at("c1.xhtml", 0));
    assert_eq!(model.place.back_to, Some((1, 0)));
}
