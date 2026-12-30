use super::end_of_book_rule_tests::{BOOK, COLUMN, ONE, Reading, Shape, TWO};
use super::jump_before_a_frame_tests::{Stored, at, at_quit};
use super::*;

/// The contents panel makes one page of a spread of two, and the layout stays.
const PANELS: [(Shape, usize); 2] = [(TWO, 1), (ONE, 2)];

const DIRECTIONS: [Direction; 2] = [Direction::Forward, Direction::Backward];

type CaretMove = (&'static str, fn(&mut Reading, SpreadRef, Direction));

const TURNS: [CaretMove; 3] = [
    ("a turn", |r, to, direction| {
        r.model.begin_turn(to, direction, Instant::now());
    }),
    ("an arrow key in Orca", |r, to, direction| {
        let now = Instant::now();
        r.model.begin_turn_with(to, direction, now, false);
    }),
    ("the caret at the end of the page", |r, to, direction| {
        r.model.begin_turn(to, direction, Instant::now());
        r.model.put_caret_at_end(to, false);
    }),
];

fn turn_that_runs(open: Stored, shape: Shape, direction: Direction, by: CaretMove) -> Reading {
    let mut reading = Reading::open(&BOOK, open, shape);
    reading.model.doc.settings.page_turn = PageTurn::Slide;
    let to = reading.model.turn_destination(direction, None);
    by.1(&mut reading, to.expect("a page to turn to"), direction);
    reading.frame();
    assert!(reading.model.place.is_turning());
    reading
}

fn end_turn(reading: &mut Reading) {
    reading.model.finish_turn();
    reading.frame();
}

fn state(reading: &Reading) -> impl PartialEq + std::fmt::Debug + use<> {
    let model = &reading.model;
    (
        reading.shown(),
        reading.library.clone(),
        model.percent(),
        model.place_to_show(),
        model.place.a11y_caret,
    )
}

#[test]
fn the_contents_panel_in_a_turn_keeps_the_place_that_it_keeps_after_the_turn() {
    for (shape, pages) in PANELS {
        for direction in DIRECTIONS {
            for by in TURNS {
                for (chapter, offset) in [(0, 37), (0, 90), (0, 185), (1, 5), (1, 15)] {
                    let what = format!("{shape:?}, {direction:?}, {}, {chapter}:{offset}", by.0);
                    let open = at(&format!("c{chapter}.xhtml"), offset);
                    let mut after = turn_that_runs(open, shape, direction, by);
                    let mut during = turn_that_runs(after.library.clone(), shape, direction, by);
                    end_turn(&mut after);
                    after.show_pages(pages);
                    during.show_pages(pages);
                    end_turn(&mut during);
                    assert_eq!(state(&during), state(&after), "{what}: the panel");
                    for reading in [&mut after, &mut during] {
                        reading.show_pages(shape.0);
                    }
                    assert_eq!(state(&during), state(&after), "{what}: the panel again");
                    for reading in [&mut after, &mut during] {
                        reading.use_shape(COLUMN);
                        reading.model.scroll_by(40.0);
                        reading.frame();
                    }
                    assert_eq!(state(&during), state(&after), "{what}: a scroll");
                }
            }
        }
    }
}

#[test]
fn a_scroll_forward_after_the_contents_panel_in_a_turn_stores_no_earlier_place() {
    let mut reading = turn_that_runs(at("c0.xhtml", 60), ONE, Direction::Forward, TURNS[0]);
    reading.show_pages(2);
    end_turn(&mut reading);
    assert_eq!(reading.library, at("c0.xhtml", 70));
    reading.use_shape(COLUMN);
    assert!(reading.model.scroll_by(40.0));
    reading.frame();
    let quit = at_quit(&mut reading.model).or(reading.library);
    assert!(quit >= at("c0.xhtml", 70), "{quit:?}");
}

#[test]
fn a_turn_back_after_the_contents_panel_in_a_turn_goes_one_page_back() {
    let mut reading = turn_that_runs(at("c0.xhtml", 60), ONE, Direction::Forward, TURNS[0]);
    reading.show_pages(2);
    end_turn(&mut reading);
    reading.show_pages(1);
    reading.turn(Direction::Backward);
    assert_eq!(reading.library, at("c0.xhtml", 60));
}

#[test]
fn a_turn_to_the_page_before_the_last_does_not_read_the_book_if_the_panel_closes() {
    let mut reading = turn_that_runs(at("c1.xhtml", 10), ONE, Direction::Forward, TURNS[0]);
    reading.show_pages(2);
    end_turn(&mut reading);
    assert_eq!(reading.library, at("c1.xhtml", 20));
    assert!(reading.model.percent() < 100, "no turn reached the end");
}
