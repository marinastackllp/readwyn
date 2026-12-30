use super::end_of_book_rule_tests::{
    Act, BOOK, COLUMN, LAYOUTS, LOW_COLUMN, ONE, Reading, Shape, TWO,
};
use super::jump_before_a_frame_tests::{at, at_quit, place};
use super::jump_to_the_end_tests::key;
use super::*;
use crate::reader::layout::{ChapterLayout, Page};
use std::fmt::Display;
use std::sync::Arc;

/// The last chapter of the second book is lower than the view.
const BOOKS: [[u32; 2]; 2] = [BOOK, [60, 10]];

type Start = (&'static str, fn(&[u32], Shape) -> Reading);

const STARTS: [Start; 5] = [
    ("the open", |book, shape| {
        Reading::open(book, at("c0.xhtml", 37), shape)
    }),
    ("the open near the end", |book, shape| {
        Reading::open(book, at("c1.xhtml", book[1] - 3), shape)
    }),
    ("a jump", |book, shape| {
        let mut reading = Reading::open(book, None, shape);
        reading.go((0, 37));
        reading
    }),
    ("a jump to the last chapter", |book, shape| {
        let mut reading = Reading::open(book, None, shape);
        reading.go((1, 7));
        reading
    }),
    ("a turn", |book, shape| {
        let mut reading = Reading::open(book, at("c0.xhtml", 30), shape);
        reading.turn(Direction::Forward);
        reading
    }),
];

const NEW: [Shape; 8] = [
    TWO,
    ONE,
    COLUMN,
    (2, 5),
    (0, 5),
    (1, 20),
    (0, 20),
    LOW_COLUMN,
];

fn assert_same(reading: &mut Reading, before: &ReaderModel, what: impl Display) {
    let position = place(before.spread_position());
    assert_eq!(place(reading.model.spread_position()), position, "{what}");
    assert_eq!(reading.model.percent(), before.percent(), "{what}");
    assert_eq!(reading.model.percent_share(), before.percent_share());
    assert_eq!(reading.model.at_end_of_book(), before.at_end_of_book());
}

#[test]
fn a_new_layout_stores_no_other_place_and_its_undo_shows_the_same_page() {
    for book in BOOKS {
        for shape in LAYOUTS {
            for (start, open) in STARTS {
                let before = open(&book, shape);
                let mut reading = open(&book, shape);
                let others = NEW.into_iter().filter(|new| *new != shape);
                let undone = others.flat_map(|new| [new, shape]);
                for new in undone.chain(NEW).chain([shape]) {
                    let what = format_args!("{book:?}, {shape:?}, {start}, then {new:?}");
                    reading.use_shape(new);
                    assert_same(&mut reading, &before.model, what);
                    if new == shape {
                        assert_eq!(reading.shown(), before.shown(), "{what}: the page");
                    }
                }
                let quit = at_quit(&mut reading.model).or(reading.library);
                let place = place(before.model.spread_position());
                assert_eq!(quit, place, "{book:?}, {shape:?}, {start}");
            }
        }
    }
}

#[test]
fn a_book_that_opens_stores_no_place_before_a_move() {
    for shape in LAYOUTS {
        for (chapter, offset, percent) in [
            ("c0.xhtml", 37, 15),
            ("c1.xhtml", 33, 97),
            ("gone.xhtml", 37, 15),
        ] {
            let mut reading = Reading::open(&BOOK, at(chapter, offset), shape);
            for new in NEW {
                reading.use_shape(new);
                assert_eq!(reading.library, at(chapter, offset), "{shape:?}, {new:?}");
                assert_eq!(reading.model.percent(), percent, "{shape:?}, {new:?}");
            }
            assert_eq!(at_quit(&mut reading.model), None, "{shape:?}, {chapter}");
            for (new, turned) in [(LOW_COLUMN, "33%"), (ONE, "29%")] {
                reading.use_shape(new);
                reading.go((0, 60));
                assert_eq!(reading.model.percent_text(), "25%", "{new:?}: a jump");
                reading.turn(Direction::Forward);
                assert_eq!(reading.model.percent_text(), turned, "{new:?}: a turn");
            }
        }
    }
}

#[test]
fn a_look_and_back_keep_the_place_inside_its_page() {
    for book in BOOKS {
        for shape in LAYOUTS {
            for new in NEW {
                let what = format!("{book:?}, {shape:?}, {new:?}");
                let stored = at("c1.xhtml", book[1] - 3);
                let mut reading = Reading::open(&book, stored.clone(), shape);
                let before = Reading::open(&book, stored, shape);
                reading.look((0, 5));
                reading.use_shape(new);
                reading.back();
                assert_eq!(at_quit(&mut reading.model), None, "{what}");
                assert_same(&mut reading, &before.model, &what);
                if new.0 > 0 {
                    assert_eq!(reading.model.place.spread.chapter, 1, "{what}");
                }
            }
        }
    }
}

type End = fn(&mut Reading, (u32, u32));

#[test]
fn a_look_while_the_chapter_loads_keeps_the_place_that_it_stored() {
    let ends: [(&str, End); 2] = [
        ("Back", |reading, _| reading.back()),
        ("a look to the same place", |reading, to| reading.look(to)),
    ];
    for shape in LAYOUTS {
        for (way, end) in ends {
            for (offset, stored) in [(37, 37), (50, 49)] {
                let what = format!("{shape:?}, {way}, {offset}");
                let mut reading = Reading::open_with(&[20, 50], None, shape, false);
                reading.go((1, offset));
                reading.look((0, 5));
                let stored = at("c1.xhtml", stored);
                assert_eq!(reading.library, stored, "{what}: the look");
                end(&mut reading, (1, offset));
                reading.load();
                let quit = at_quit(&mut reading.model).or(reading.library);
                assert_eq!(quit, stored, "{what}");
            }
        }
    }
}

#[test]
fn a_look_on_the_first_page_while_a_new_book_loads_keeps_its_start() {
    let mut reading = Reading::open_with(&[10], None, ONE, false);
    reading.look((0, 5));
    reading.load();
    assert_eq!(reading.library, at("c0.xhtml", 0), "the load");
    reading.use_shape((1, 5));
    assert_eq!(reading.library, at("c0.xhtml", 0), "smaller pages");
}

#[test]
fn a_look_before_the_frame_of_a_jump_keeps_the_place_that_it_stored() {
    let mut reading = Reading::open(&BOOK, None, ONE);
    reading.model.go_to(0, 37);
    reading.look((0, 5));
    assert_eq!(reading.library, at("c0.xhtml", 30), "the look");
    reading.use_shape((1, 20));
    reading.back();
    assert_eq!(at_quit(&mut reading.model), None);
    assert_eq!(reading.library, at("c0.xhtml", 30));
}

#[test]
fn a_move_counts_in_the_layout_that_it_was_made_in() {
    let mut reading = Reading::open(&BOOK, at("c0.xhtml", 10), COLUMN);
    assert!(reading.model.scroll_by(450.0));
    reading.use_shape((1, 20));
    assert_eq!(reading.library, at("c0.xhtml", 25), "a scroll");

    let mut reading = Reading::open(&BOOK, at("c1.xhtml", 20), ONE);
    let to = reading.model.turn_destination(Direction::Forward, None);
    let to = to.expect("the last page");
    reading.model.doc.settings.page_turn = PageTurn::Slide;
    let now = Instant::now();
    assert!(!reading.model.begin_turn(to, Direction::Forward, now));
    reading.model.doc.settings.font_size = Some(5.0);
    reading.model.use_layout_key(key(5.0));
    reading.load();
    assert!(!reading.model.at_last_spread());
    assert_eq!(reading.model.percent(), 100, "a page turn");
    assert_eq!(reading.library, at("c1.xhtml", 40), "a page turn");
}

#[test]
fn a_jump_or_a_look_right_after_the_scroll_to_the_last_screen_keeps_the_book_read() {
    let acts: [(&str, Act); 2] = [
        ("a jump on the last screen", |r| r.go((1, 33))),
        ("a look, Back", |r| {
            r.look((0, 5));
            r.back();
        }),
    ];
    for shape in [COLUMN, LOW_COLUMN] {
        for (what, act) in acts {
            let mut reading = Reading::open(&BOOK, at("c1.xhtml", 33), shape);
            assert!(reading.model.scroll_by(-60.0));
            assert!(reading.model.scroll_by(400.0));
            assert_eq!(
                reading.model.percent(),
                100,
                "{shape:?}, {what}: the scroll"
            );
            act(&mut reading);
            assert_eq!(reading.model.percent(), 100, "{shape:?}, {what}");
            assert_eq!(reading.library, at("c1.xhtml", 40), "{shape:?}, {what}");
        }
    }
}

#[test]
fn a_jump_right_after_the_load_of_a_book_that_fits_keeps_it_read() {
    for shape in LAYOUTS {
        let mut reading = Reading::open_with(&[10], None, shape, false);
        reading.loaded = true;
        reading.lay_out();
        reading.go((0, 7));
        assert_eq!(reading.model.percent(), 100, "{shape:?}");
        assert_eq!(reading.library, at("c0.xhtml", 10), "{shape:?}");
    }
}

#[test]
fn the_column_keeps_its_distance_when_a_note_moves_the_starts_of_its_lines() {
    for moved in [-2, 2] {
        let mut reading = Reading::open(&BOOK, at("c0.xhtml", 20), COLUMN);
        assert!(reading.model.scroll_by(100.0));
        reading.frame();
        let before = reading.shown();
        let mut chapter = ChapterLayout::clone(&reading.model.pages.layouts[&0]);
        for page in &mut chapter.pages {
            let mut new = Page::clone(page);
            new.lines[1].fragments[0].start = page.start.saturating_add_signed(5 + moved);
            *page = Arc::new(new);
        }
        reading.model.pages.layouts.insert(0, Arc::new(chapter));
        reading.frame();
        assert_eq!(reading.shown(), before, "{moved}");
    }
}

#[test]
fn a_short_scroll_from_the_end_and_the_end_key_keep_the_book_read() {
    let mut reading = Reading::open(&BOOK, at("c1.xhtml", 40), COLUMN);
    assert!(reading.model.scroll_by(-60.0));
    assert!(reading.model.percent() < 100);
    reading.go((1, 40));
    assert_eq!(reading.model.percent(), 100);
    assert_eq!(reading.library, at("c1.xhtml", 40));
}

#[test]
fn a_move_of_the_voice_before_the_layout_is_the_reading_position() {
    for shape in LAYOUTS {
        for new in NEW {
            let what = format!("{shape:?}, {new:?}");
            let heard = || {
                let mut reading = Reading::open_with(&BOOK, at("c1.xhtml", 7), shape, false);
                reading.model.move_before_layout(20);
                reading.use_shape(new);
                reading.model.move_before_layout(33);
                reading
            };
            let quit = at_quit(&mut heard().model);
            assert_eq!(quit, at("c1.xhtml", 33), "{what}: a quit during the load");

            let mut reading = heard();
            reading.load();
            let top = reading.model.current_offset().expect("a page");
            // On larger pages, the word can be on the first page, and the last screen can start in
            // the chapter before.
            let page = if new.1 > 10 {
                format!("c{}.xhtml", reading.model.place.spread.chapter)
            } else {
                assert!((8..=33).contains(&top), "{what}: the page starts at {top}");
                "c1.xhtml".to_owned()
            };
            assert_eq!(reading.library, at(&page, top), "{what}");
        }
    }
}

#[test]
fn the_contents_panel_keeps_the_page_of_a_voice_that_read_on_before_the_layout() {
    let mut reading = Reading::open(&BOOK, at("c1.xhtml", 7), TWO);
    reading.use_shape(ONE);
    reading.loaded = false;
    reading.use_shape((1, 5));
    reading.model.move_before_layout(33);
    reading.load();
    assert_eq!(reading.model.current_offset(), Some(30));
    reading.use_shape((2, 5));
    assert_eq!(reading.model.current_offset(), Some(30));
}

type Relay = (&'static str, fn(&mut Reading));

const RELAYS: [Relay; 4] = [
    ("a larger window", |r| r.resize(20)),
    ("a smaller window", |r| r.resize(5)),
    ("one page", |r| r.use_shape(ONE)),
    ("two pages", |r| r.use_shape(TWO)),
];

type Move = (&'static str, fn(&mut Reading));

const COLUMN_MOVES: [Move; 3] = [
    ("a scroll down", |r| assert!(r.model.scroll_by(750.0))),
    ("a scroll up", |r| assert!(r.model.scroll_by(-750.0))),
    ("a jump", |r| r.go((0, 160))),
];

fn shows(model: &ReaderModel, (chapter, offset): (u32, u32)) -> bool {
    model.place.spread.chapter == chapter
        && model
            .spread_layout_pages()
            .iter()
            .any(|(_, page)| page.start <= offset && offset < page.end)
}

#[test]
fn a_new_layout_of_the_pages_shows_the_place_of_the_last_move_in_the_column() {
    for shape in [TWO, ONE] {
        for (first, lay_out_first) in RELAYS {
            for (moved, step) in COLUMN_MOVES {
                for (then, lay_out_again) in RELAYS {
                    let what = format!("{shape:?}, {first}, {moved}, {then}");
                    let mut reading = Reading::open(&BOOK, at("c0.xhtml", 97), shape);
                    lay_out_first(&mut reading);
                    reading.use_shape(COLUMN);
                    step(&mut reading);
                    reading.frame();
                    let stored = reading.library.clone();
                    assert_ne!(stored, at("c0.xhtml", 97), "{what}: the move");
                    let (_, offset) = stored.clone().expect("a stored place");
                    reading.use_shape(shape);
                    lay_out_again(&mut reading);
                    assert!(shows(&reading.model, (0, offset)), "{what}: {offset}");
                    assert_eq!(reading.library, stored, "{what}");
                    reading.turn(Direction::Forward);
                    assert!(reading.library > stored, "{what}: {:?}", reading.library);
                }
            }
        }
    }
}

#[test]
fn a_move_in_the_column_ends_the_silence_of_the_new_layout_before_it() {
    for (moved, step) in COLUMN_MOVES {
        let mut reading = Reading::open(&BOOK, at("c0.xhtml", 97), ONE);
        reading.resize(20);
        reading.use_shape((0, 20));
        assert!(reading.model.place.relaid(), "{moved}: no move yet");
        step(&mut reading);
        assert!(!reading.model.place.relaid(), "{moved}");
    }
}
