use super::end_of_book_rule_tests::{BOOK, COLUMN, ONE, Reading, TWO};
use super::jump_before_a_frame_tests::at;
use super::*;

fn caret_shows(model: &ReaderModel) -> bool {
    let (chapter, caret) = model.place.a11y_caret.expect("a caret");
    let pages = model.spread_layout_pages();
    let mut pages = pages.iter();
    chapter == model.place.spread.chapter
        && pages.any(|(_, page)| page.start <= caret && caret < page.end)
}

type Step = (&'static str, fn(&mut Reading));

const BEFORE: [Step; 4] = [
    ("nothing", |_| {}),
    ("a larger window", |r| r.resize(20)),
    ("one page", |r| r.use_shape(ONE)),
    ("two pages", |r| r.use_shape(TWO)),
];

const SCROLLS: [Step; 3] = [
    ("a scroll down", |r| assert!(r.model.scroll_by(1500.0))),
    ("a scroll up", |r| assert!(r.model.scroll_by(-900.0))),
    ("a scroll to the next chapter", |r| {
        assert!(r.model.scroll_by(3600.0));
        assert_eq!(r.model.place.spread.chapter, 1);
    }),
];

#[test]
fn the_pages_after_a_scroll_hold_the_caret_of_the_screen_reader() {
    for shape in [TWO, ONE] {
        for (before, lay_out) in BEFORE {
            for (moved, scroll) in SCROLLS {
                let what = format!("{shape:?}, {before}, {moved}");
                let mut reading = Reading::open(&BOOK, at("c0.xhtml", 77), shape);
                reading.turn(Direction::Forward);
                reading.model.place.a11y_caret = Some((0, 83));
                lay_out(&mut reading);
                reading.use_shape(COLUMN);
                scroll(&mut reading);
                reading.frame();
                let stored = reading.library.clone();
                reading.use_shape(shape);
                assert!(caret_shows(&reading.model), "{what}");
                assert_eq!(reading.library, stored, "{what}");
            }
        }
    }
}

#[test]
fn an_old_caret_does_not_come_back_with_a_turn_to_its_chapter() {
    for shape in [TWO, ONE] {
        for (open, caret, scroll, back) in [
            (at("c0.xhtml", 77), (0, 77), 4100.0, Direction::Backward),
            (at("c1.xhtml", 25), (1, 25), -900.0, Direction::Forward),
        ] {
            let what = format!("{shape:?}, a turn {back:?}");
            let mut reading = Reading::open(&BOOK, open, shape);
            reading.model.place.a11y_caret = Some(caret);
            reading.frame();
            reading.use_shape(COLUMN);
            assert!(reading.model.scroll_by(scroll), "{what}");
            reading.frame();
            assert_ne!(reading.model.place.spread.chapter, caret.0, "{what}");
            reading.use_shape(shape);
            assert!(caret_shows(&reading.model), "{what}");
            for _ in 0..40 {
                if reading.model.place.spread.chapter == caret.0 {
                    break;
                }
                reading.turn(back);
            }
            assert_eq!(reading.model.place.spread.chapter, caret.0, "{what}");
            // `None`: the start of the spread.
            let caret = reading.model.place.a11y_caret;
            assert!(caret.is_none() || caret_shows(&reading.model), "{what}");
        }
    }
}

/// The page of the jump starts before its place.
#[test]
fn a_new_layout_after_a_jump_has_the_caret_at_its_place() {
    for shape in [TWO, ONE, COLUMN] {
        for new in [TWO, ONE, (2, 5), (1, 20)] {
            for caret in [137, 37] {
                let what = format!("{shape:?}, {new:?}, a caret at {caret}");
                let mut reading = Reading::open(&BOOK, None, shape);
                reading.model.go_to(0, 137);
                reading.model.place.a11y_caret = Some((0, caret));
                reading.frame();
                reading.use_shape(COLUMN);
                reading.use_shape(new);
                assert_eq!(reading.model.place.a11y_caret, Some((0, 137)), "{what}");
            }
        }
    }
}

#[test]
fn a_jump_leaves_the_caret_that_the_screen_reader_keeps() {
    let mut reading = Reading::open(&BOOK, at("c0.xhtml", 37), ONE);
    reading.use_shape((1, 20));
    reading.model.go_to(0, 137);
    reading.model.place.a11y_caret = Some((0, 37));
    reading.frame();
    assert_eq!(reading.model.place.a11y_caret, Some((0, 37)));
}

type Change = (&'static str, fn(&mut Reading, usize));

/// The caret stands on the last line of the pages, after the place. The number of pages stays, and
/// the last change leaves the caret outside the pages that show.
const AWAY: [Change; 4] = [
    ("a larger text", |r, pages| r.use_shape((pages, 4))),
    ("two sizes of the text", |r, pages| {
        r.use_shape((pages, 5));
        r.use_shape((pages, 4));
    }),
    ("the view Scroll and a larger text", |r, pages| {
        r.use_shape(COLUMN);
        r.use_shape((pages, 4));
    }),
    (
        "the view Scroll, the pages, and a larger text",
        |r, pages| {
            r.use_shape(COLUMN);
            r.use_shape((pages, 4));
            r.use_shape(COLUMN);
            r.use_shape((pages, 4));
        },
    ),
];

#[test]
fn a_caret_that_showed_stays_at_the_point_of_the_reading() {
    for (shape, pages) in [(TWO, 2), (ONE, 1), (COLUMN, 1)] {
        for (what, change) in AWAY {
            let mut reading = Reading::open(&BOOK, at("c0.xhtml", 100), shape);
            reading.model.place.a11y_caret = Some((0, 109));
            reading.frame();
            change(&mut reading, pages);
            assert!(!caret_shows(&reading.model), "{shape:?}, {what}");
            let caret = reading.model.place.a11y_caret;
            assert_eq!(caret, Some((0, 109)), "{shape:?}, {what}");
            assert_eq!(reading.library, at("c0.xhtml", 100), "{shape:?}, {what}");
        }
    }
}

/// The start of the page that a new window size shows can be before the place.
#[test]
fn a_new_window_size_brings_the_caret_to_the_place_and_not_in_front_of_it() {
    for (size, page) in [(15, 90), (8, 96)] {
        let mut reading = Reading::open(&BOOK, at("c0.xhtml", 100), ONE);
        reading.model.place.a11y_caret = Some((0, 108));
        reading.frame();
        reading.resize(size);
        assert_eq!(reading.model.current_offset(), Some(page), "{size}");
        assert_eq!(reading.model.place.a11y_caret, Some((0, 100)), "{size}");
    }
}

#[test]
fn an_old_caret_comes_to_the_place_and_not_in_front_of_it() {
    for new in [(1, 15), (2, 15), (1, 30)] {
        let mut reading = Reading::open(&BOOK, at("c0.xhtml", 20), COLUMN);
        reading.model.place.a11y_caret = Some((0, 25));
        reading.frame();
        assert!(reading.model.scroll_by(2400.0));
        reading.frame();
        let (_, stored) = reading.library.clone().expect("the place of the scroll");
        reading.use_shape(new);
        assert_eq!(reading.model.place.a11y_caret, Some((0, stored)), "{new:?}");
        assert!(caret_shows(&reading.model), "{new:?}");
    }
}

/// The contents panel makes one page of a spread of two, and the layout stays.
#[test]
fn a_page_on_the_right_shows_again_after_the_contents_panel() {
    let mut reading = Reading::open(&BOOK, None, ONE);
    for _ in 0..3 {
        reading.turn(Direction::Forward);
    }
    assert_eq!(reading.library, at("c0.xhtml", 30));
    reading.use_shape(TWO);
    assert_eq!(reading.model.current_offset(), Some(20), "the left page");
    reading.use_shape(ONE);
    assert_eq!(reading.model.current_offset(), Some(30));
}

#[test]
fn a_caret_that_showed_in_the_next_chapter_stays_there() {
    let mut reading = Reading::open(&BOOK, at("c0.xhtml", 190), COLUMN);
    let caret = (1, 5);
    assert!(reading.model.spread_holds(caret.0, caret.1, 1));
    reading.model.place.a11y_caret = Some(caret);
    reading.frame();
    reading.use_shape(TWO);
    reading.resize(9);
    assert_eq!(reading.model.place.a11y_caret, Some(caret), "a window size");
    reading.use_shape((2, 9));
    reading.use_shape((1, 9));
    assert_eq!(reading.model.place.a11y_caret, Some(caret), "one page");
    assert_eq!(reading.model.place.spread.chapter, 0);
}

#[test]
fn a_window_size_in_the_view_scroll_moves_no_caret() {
    let mut reading = Reading::open(&BOOK, at("c0.xhtml", 20), COLUMN);
    reading.model.place.a11y_caret = Some((0, 25));
    reading.frame();
    assert!(reading.model.scroll_by(2400.0));
    reading.frame();
    reading.resize(9);
    assert_eq!(reading.model.place.a11y_caret, Some((0, 25)));
}

#[test]
fn a_text_size_in_the_view_scroll_brings_an_old_caret_to_the_place() {
    for (scroll, chapter) in [(2400.0, 0), (4100.0, 1)] {
        let mut reading = Reading::open(&BOOK, at("c0.xhtml", 77), COLUMN);
        reading.model.place.a11y_caret = Some((0, 77));
        reading.frame();
        assert!(reading.model.scroll_by(scroll));
        reading.frame();
        let (_, stored) = reading.library.clone().expect("the place of the scroll");
        reading.use_shape((0, 9));
        assert_eq!(reading.model.place.a11y_caret, Some((chapter, stored)));
    }
}

fn turn_that_runs(moves_caret: bool) -> Reading {
    let mut reading = Reading::open(&BOOK, at("c0.xhtml", 100), ONE);
    reading.model.doc.settings.page_turn = PageTurn::Slide;
    reading.model.place.a11y_caret = Some((0, 104));
    reading.resize(9);
    assert!(reading.model.place.relaid());
    let back = Direction::Backward;
    let to = reading.model.turn_destination(back, None);
    let to = to.expect("a page before");
    let now = Instant::now();
    reading.model.begin_turn_with(to, back, now, moves_caret);
    reading.frame();
    reading
}

#[test]
fn a_turn_that_runs_ends_the_silence_of_the_new_layout() {
    assert!(!turn_that_runs(true).model.place.relaid());
}

/// The new text size ends the turn, and the page before never comes.
#[test]
fn a_text_size_in_a_turn_keeps_the_caret_at_the_page_that_stays() {
    for (moves_caret, caret) in [(true, 100), (false, 104)] {
        let mut reading = turn_that_runs(moves_caret);
        reading.use_shape((1, 20));
        let what = format!("a turn that moves the caret: {moves_caret}");
        assert_eq!(reading.library, at("c0.xhtml", 100), "{what}");
        assert_eq!(reading.model.place.a11y_caret, Some((0, caret)), "{what}");
    }
}
