use super::end_of_book_rule_tests::{BOOK, COLUMN, ONE, Reading, Shape, TWO};
use super::jump_before_a_frame_tests::at;
use super::*;
use crate::reader::keyselect::{CaretMove, KeyStep};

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
    let caret = Some((0, 100));
    assert_eq!(reading.model.place.a11y_caret, caret, "the scroll moves it");
    reading.resize(9);
    assert_eq!(reading.model.place.a11y_caret, caret);
}

#[test]
fn a_text_size_in_the_view_scroll_moves_no_caret() {
    for (scroll, chapter) in [(2400.0, 0), (4100.0, 1)] {
        let mut reading = Reading::open(&BOOK, at("c0.xhtml", 77), COLUMN);
        reading.model.place.a11y_caret = Some((0, 77));
        reading.frame();
        assert!(reading.model.scroll_by(scroll));
        reading.frame();
        assert_eq!(reading.model.place.spread.chapter, chapter);
        let stored = reading.library.clone();
        let caret = reading.model.place.a11y_caret;
        assert!(
            reading
                .model
                .spread_holds(chapter, caret.expect("a caret").1, 1)
        );
        reading.use_shape((0, 9));
        assert_eq!(reading.model.place.a11y_caret, caret);
        assert_eq!(reading.library, stored);
    }
}

/// Where the document of the screen reader has its caret: Say All reads on from there.
fn reads_on_from(model: &ReaderModel) -> (u32, u32) {
    let chapter = model.place.spread.chapter;
    let caret = model.place.a11y_caret.filter(|(of, _)| *of == chapter);
    caret.unwrap_or_else(|| (chapter, model.current_offset().expect("a layout")))
}

const NEXT_SCREEN: Step = ("a scroll", |r| assert!(r.model.scroll_by(600.0)));

#[test]
fn a_scroll_after_a_text_size_in_the_view_scroll_leaves_no_caret_behind() {
    let larger: Step = ("a larger text", |r| r.use_shape((0, 9)));
    let smaller: Step = ("a smaller text", |r| r.use_shape((0, 11)));
    for (chapter, steps) in [
        (0, vec![larger, NEXT_SCREEN, NEXT_SCREEN]),
        (0, vec![smaller, NEXT_SCREEN]),
        (1, vec![larger, NEXT_SCREEN]),
    ] {
        let open = at(&format!("c{chapter}.xhtml"), 177);
        let mut reading = Reading::open(&[200, 200, 200], open, COLUMN);
        reading.model.place.a11y_caret = Some((chapter, 177));
        reading.frame();
        assert!(reading.model.scroll_by(1500.0));
        reading.frame();
        for (step, act) in steps {
            act(&mut reading);
            reading.frame();
            let what = format!("chapter {chapter}, {step}");
            let place = reading.model.current_offset().expect("a layout");
            assert_eq!(
                reads_on_from(&reading.model),
                (chapter + 1, place),
                "{what}"
            );
        }
    }
}

fn begin_turn_with_an_arrow_key(reading: &mut Reading) {
    let model = &mut reading.model;
    let to = model.turn_destination(Direction::Forward, None);
    let to = to.expect("a page after");
    model.begin_turn_with(to, Direction::Forward, Instant::now(), false);
}

fn turn_with_an_arrow_key(reading: &mut Reading) {
    begin_turn_with_an_arrow_key(reading);
    assert!(reading.model.finish_turn());
}

/// The pages put an old caret at the place. That caret is not the point of a reading.
#[test]
fn the_caret_that_the_pages_put_at_the_place_goes_with_a_scroll() {
    for shape in [TWO, ONE] {
        for (scrolled, chapter) in [(1500.0, 0), (4100.0, 1)] {
            let what = format!("{shape:?}, chapter {chapter}");
            let mut reading = pages_after_a_scroll(shape, scrolled);
            assert!(caret_shows(&reading.model), "{what}");
            reading.use_shape(COLUMN);
            NEXT_SCREEN.1(&mut reading);
            reading.frame();
            let place = reading.model.current_offset().expect("a layout");
            assert_eq!(reads_on_from(&reading.model), (chapter, place), "{what}");
        }
    }
}

fn pages_after_a_scroll(shape: Shape, scrolled: f32) -> Reading {
    let mut reading = Reading::open(&[200, 200], at("c0.xhtml", 77), COLUMN);
    reading.model.place.a11y_caret = Some((0, 77));
    reading.frame();
    assert!(reading.model.scroll_by(scrolled));
    reading.frame();
    reading.use_shape(shape);
    reading
}

#[test]
fn a_turn_with_an_arrow_key_keeps_the_caret_that_a_layout_put_at_the_place() {
    let layouts: [Step; 3] = [
        ("a larger text", |r| r.use_shape((2, 8))),
        ("the contents panel", |r| r.use_shape(ONE)),
        ("a window size", |r| r.resize(8)),
    ];
    for (layout, lay_out) in layouts {
        let mut reading = Reading::open(&[200, 200], at("c0.xhtml", 7), TWO);
        reading.model.place.a11y_caret = Some((0, 7));
        turn_with_an_arrow_key(&mut reading);
        reading.frame();
        assert_eq!(reading.model.place.a11y_caret, Some((0, 7)), "{layout}");
        lay_out(&mut reading);
        let caret = Some((0, 20));
        assert_eq!(reading.model.place.a11y_caret, caret, "{layout}");
        for turn in 1..3 {
            turn_with_an_arrow_key(&mut reading);
            reading.frame();
            let what = format!("{layout}, turn {turn}");
            assert_eq!(reading.model.place.a11y_caret, caret, "{what}");
        }
    }
}

#[test]
fn the_caret_that_a_window_size_put_at_the_place_goes_with_a_scroll() {
    let mut reading = Reading::open(&BOOK, at("c0.xhtml", 60), (1, 20));
    reading.model.place.a11y_caret = Some((0, 79));
    reading.frame();
    reading.resize(5);
    assert_eq!(reading.model.place.a11y_caret, Some((0, 60)));
    reading.use_shape(COLUMN);
    NEXT_SCREEN.1(&mut reading);
    let place = reading.model.current_offset().expect("a layout");
    assert_eq!(reads_on_from(&reading.model), (0, place));
}

/// The document showed no caret, and the turn has none to keep.
#[test]
fn a_turn_with_an_arrow_key_drops_the_caret_that_replaced_one_of_another_chapter() {
    for shape in [TWO, ONE] {
        for ended in [false, true] {
            let what = format!("{shape:?}, a turn that a larger text ends: {ended}");
            let mut reading = pages_after_a_scroll(shape, 4100.0);
            if ended {
                begin_turn_with_an_arrow_key(&mut reading);
                reading.use_shape((shape.0, 8));
            }
            assert!(caret_shows(&reading.model), "{what}");
            turn_with_an_arrow_key(&mut reading);
            reading.frame();
            let place = reading.model.current_offset().expect("a layout");
            assert_eq!(reads_on_from(&reading.model), (1, place), "{what}");
        }
    }
}

#[test]
fn a_turn_with_an_arrow_key_keeps_the_caret_that_the_reader_put_at_the_place() {
    let steps: [Step; 2] = [
        ("the screen reader", |r| {
            let caret = r.model.place.a11y_caret;
            let (chapter, offset) = caret.expect("a caret");
            r.model.say_caret_reach(chapter, offset);
            r.model.place.a11y_caret = r.model.caret_after_reach(chapter, offset, true);
        }),
        ("the start of the line", |r| {
            assert_eq!(r.model.move_caret(KeyStep::LineStart), CaretMove::Moved);
        }),
    ];
    for (step, put) in steps {
        let mut reading = pages_after_a_scroll(ONE, 4100.0);
        let caret = reading.model.place.a11y_caret;
        put(&mut reading);
        assert_eq!(reading.model.place.a11y_caret, caret, "{step}");
        turn_with_an_arrow_key(&mut reading);
        assert_eq!(reading.model.place.a11y_caret, caret, "{step}");
    }
}

#[test]
fn up_over_the_start_of_a_chapter_keeps_its_caret_after_a_scroll_into_the_chapter() {
    for shape in [TWO, ONE] {
        let mut reading = pages_after_a_scroll(shape, 3750.0);
        let model = &mut reading.model;
        assert_eq!(model.place.a11y_caret, Some((1, 0)), "{shape:?}");
        model.doc.settings.page_turn = PageTurn::Slide;
        let up = model.move_caret(KeyStep::PreviousLine);
        assert_eq!(up, CaretMove::PreviousSpread, "{shape:?}");
        let back = Direction::Backward;
        let to = model.turn_destination(back, None);
        let to = to.expect("a page before");
        assert_eq!(to.chapter, 0, "{shape:?}");
        model.begin_turn(to, back, Instant::now());
        model.put_caret_at_end(to, false);
        reading.frame();
        assert!(reading.model.finish_turn(), "{shape:?}");
        reading.frame();
        let model = &mut reading.model;
        let last = model.last_caret_of(model.place.spread, false);
        let last = last.expect("a line");
        assert_eq!(model.place.a11y_caret, Some((0, last)), "{shape:?}");
        let up = model.move_caret(KeyStep::PreviousLine);
        assert_eq!(up, CaretMove::Moved, "{shape:?}");
    }
}

#[test]
fn down_over_the_end_of_a_chapter_leaves_no_caret_after_a_scroll_into_the_chapter() {
    let mut reading = Reading::open(&[200, 200, 200], at("c0.xhtml", 77), COLUMN);
    reading.model.place.a11y_caret = Some((0, 77));
    reading.frame();
    assert!(reading.model.scroll_by(9150.0));
    reading.frame();
    reading.use_shape((1, 40));
    let model = &mut reading.model;
    assert_eq!(model.place.a11y_caret, Some((1, 180)));
    model.doc.settings.page_turn = PageTurn::Slide;
    assert_eq!(model.move_caret(KeyStep::NextLine), CaretMove::NextSpread);
    reading.turn(Direction::Forward);
    let model = &mut reading.model;
    assert_eq!(
        (model.place.spread.chapter, model.place.a11y_caret),
        (2, None)
    );
    assert_eq!(model.move_caret(KeyStep::NextLine), CaretMove::Moved);
    assert_eq!(model.place.a11y_caret, Some((2, 20)));
}

#[test]
fn a_turn_with_an_arrow_key_keeps_the_caret_of_a_jump_to_the_place_where_a_layout_put_one() {
    let mut reading = pages_after_a_scroll(ONE, 3750.0);
    let caret = Some((1, 0));
    assert_eq!(reading.model.place.a11y_caret, caret);
    reading.model.go_to(1, 0);
    reading.model.place.a11y_caret = caret;
    reading.frame();
    turn_with_an_arrow_key(&mut reading);
    assert_eq!(reading.model.place.a11y_caret, caret);
}

/// The view Scroll ends the turn, and the chapter before never comes.
#[test]
fn the_caret_that_the_pages_put_at_the_place_does_not_stay_after_a_turn_that_never_ends() {
    let mut reading = Reading::open(&[200, 200], at("c0.xhtml", 177), COLUMN);
    reading.model.place.a11y_caret = Some((0, 177));
    reading.frame();
    assert!(reading.model.scroll_by(900.0));
    reading.frame();
    reading.use_shape(ONE);
    let page = reading.model.place.spread;
    assert_eq!((page.chapter, page.page), (1, 0));
    reading.model.doc.settings.page_turn = PageTurn::Slide;
    let back = Direction::Backward;
    let to = reading.model.turn_destination(back, None);
    let to = to.expect("a page before");
    assert_eq!(to.chapter, 0);
    reading.model.begin_turn(to, back, Instant::now());
    reading.frame();
    reading.use_shape(COLUMN);
    NEXT_SCREEN.1(&mut reading);
    reading.frame();
    let place = reading.model.current_offset().expect("a layout");
    assert_eq!(reads_on_from(&reading.model), (1, place));
}

#[test]
fn a_turn_of_the_reading_keeps_the_caret_that_a_layout_put_at_the_place() {
    for (scrolled, chapter) in [(1500.0, 0), (4100.0, 1)] {
        let mut reading = pages_after_a_scroll(ONE, scrolled);
        reading.model.doc.settings.page_turn = PageTurn::Slide;
        let caret = reading.model.place.a11y_caret;
        let (_, offset) = caret.expect("a caret");
        let to = reading.model.turn_destination(Direction::Forward, None);
        let to = to.expect("a page after");
        let after = reading.model.caret_after_reach(chapter, offset + 12, false);
        let now = Instant::now();
        reading.model.begin_turn(to, Direction::Forward, now);
        reading.model.place.a11y_caret = after;
        assert!(reading.model.finish_turn());
        assert_eq!(reading.model.place.a11y_caret, caret, "chapter {chapter}");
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
