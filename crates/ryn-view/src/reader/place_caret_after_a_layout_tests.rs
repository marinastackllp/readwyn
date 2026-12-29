use super::end_of_book_rule_tests::{BOOK, COLUMN, ONE, Reading, TWO};
use super::jump_before_a_frame_tests::at;
use super::*;

fn caret_shows(model: &ReaderModel) -> bool {
    let spread = model.place.spread.chapter;
    let (chapter, caret) = model.place.a11y_caret.unwrap_or((spread, u32::MAX));
    let pages = model.spread_layout_pages();
    let mut pages = pages.iter();
    chapter == spread && pages.any(|(_, page)| page.start <= caret && caret < page.end)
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
fn a_new_layout_keeps_the_caret_of_a_jump_at_its_place() {
    for shape in [TWO, ONE, COLUMN] {
        for new in [TWO, ONE, (2, 5), (1, 20)] {
            let mut reading = Reading::open(&BOOK, None, shape);
            reading.go((0, 137));
            reading.model.place.a11y_caret = Some((0, 137));
            reading.use_shape(COLUMN);
            reading.use_shape(new);
            let caret = reading.model.place.a11y_caret;
            assert_eq!(caret, Some((0, 137)), "{shape:?}, {new:?}");
            assert!(caret_shows(&reading.model), "{shape:?}, {new:?}");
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

#[test]
fn a_setting_that_ends_a_turn_brings_the_caret_back_to_the_pages_that_show() {
    let mut reading = Reading::open(&BOOK, at("c0.xhtml", 37), ONE);
    reading.model.doc.settings.page_turn = PageTurn::Slide;
    let to = reading.model.turn_destination(Direction::Forward, None);
    let to = to.expect("a next page");
    let now = Instant::now();
    assert!(!reading.model.begin_turn(to, Direction::Forward, now));
    assert!(!caret_shows(&reading.model), "the caret goes ahead");
    reading.model.use_settings(ReaderSettings {
        page_turn: PageTurn::Fade,
        ..reading.model.doc.settings
    });
    assert!(caret_shows(&reading.model));
}
