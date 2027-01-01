use super::end_of_book_rule_tests::{BOOK, COLUMN, LOW_COLUMN, ONE, Reading, Shape, TWO};
use super::jump_before_a_frame_tests::{ENDS, Stored, at, at_quit};
use super::*;
use crate::reader::bookmarks::BookmarkToggle;

const SHAPES: [Shape; 7] = [TWO, ONE, COLUMN, LOW_COLUMN, (1, 40), (2, 5), (0, 5)];

type Jump = (&'static str, fn(&mut Reading, (u32, u32)));

const JUMPS: [Jump; 2] = [
    ("the slider", |r, to| r.go(to)),
    ("the contents", |r, to| r.contents(to)),
];

fn stored(chapter: u32, offset: u32) -> Stored {
    at(&format!("c{chapter}.xhtml"), offset)
}

fn shows_line(model: &ReaderModel, (chapter, offset): (u32, u32)) -> bool {
    model.spread_holds(chapter, offset, model.pages.pages_per_spread())
}

#[test]
fn a_jump_in_the_pages_stores_its_line_and_the_book_opens_there_in_each_layout() {
    jump_and_open_in_each_layout(|shape| shape.0 > 0);
}

#[test]
fn a_jump_in_the_column_stores_its_line_and_the_book_opens_there_in_each_layout() {
    jump_and_open_in_each_layout(|shape| shape.0 == 0);
}

fn jump_and_open_in_each_layout(jumps_in: fn(&Shape) -> bool) {
    for shape in SHAPES.into_iter().filter(jumps_in) {
        for (way, jump) in JUMPS {
            for to in [(0, 47), (0, 125), (1, 0), (1, 5), (1, 27), (1, 39)] {
                let what = format!("{shape:?}, {way}, {to:?}");
                let mut reading = Reading::open(&BOOK, None, shape);
                jump(&mut reading, to);
                assert_eq!(reading.library, stored(to.0, to.1), "{what}");
                let percent = percent_of(to);
                assert_eq!(reading.model.percent(), percent, "{what}");
                assert_eq!(at_quit(&mut reading.model), None, "{what}: the quit");
                for new in SHAPES {
                    let mut again = Reading::open(&BOOK, reading.library.clone(), new);
                    let what = format!("{what}, opens in {new:?}");
                    assert!(shows_line(&again.model, to), "{what}");
                    assert_eq!(at_quit(&mut again.model), None, "{what}");
                }
            }
        }
    }
}

fn percent_of((chapter, offset): (u32, u32)) -> u64 {
    ryn_api::reading_place::percent_at(&BOOK, chapter, offset)
}

#[test]
fn a_jump_to_the_end_stores_the_last_line_and_does_not_read_the_book() {
    for shape in SHAPES {
        for end in ENDS {
            let mut reading = Reading::open(&BOOK, None, shape);
            reading.model.go_to(1, 40);
            assert_eq!(end(&mut reading.model), stored(1, 39), "{shape:?}");
            assert!(reading.model.percent() < 100, "{shape:?}");
        }
    }
}

#[test]
fn a_jump_to_a_line_that_shows_stores_it_and_a_search_does_not() {
    for (shape, from, to) in [
        (TWO, (0, 40), (0, 55)),
        (ONE, (0, 40), (0, 45)),
        (COLUMN, (0, 40), (0, 45)),
        (LOW_COLUMN, (1, 0), (1, 25)),
    ] {
        for (way, jump) in JUMPS {
            let mut reading = Reading::open(&BOOK, None, shape);
            reading.go(from);
            jump(&mut reading, to);
            assert_eq!(reading.library, stored(to.0, to.1), "{shape:?}, {way}");
        }
    }
    for (shape, from, to) in [(TWO, (0, 40), (0, 55)), (LOW_COLUMN, (1, 0), (1, 25))] {
        let mut reading = Reading::open(&BOOK, None, shape);
        reading.go(from);
        reading.look(to);
        assert_eq!(reading.model.place.back_to, None, "{shape:?}");
        assert_eq!(reading.library, stored(from.0, from.1), "{shape:?}");
        assert_eq!(at_quit(&mut reading.model), None, "{shape:?}");
    }
}

#[test]
fn stay_here_after_two_matches_on_one_page_stores_the_second() {
    for shape in [TWO, ONE, LOW_COLUMN] {
        let mut reading = Reading::open(&BOOK, None, shape);
        reading.look((1, 21));
        reading.look((1, 27));
        assert!(reading.model.place.stay_here(), "{shape:?}");
        reading.frame();
        assert_eq!(reading.library, stored(1, 27), "{shape:?}");
    }
}

#[test]
fn the_voice_at_the_end_of_the_column_moves_the_place_on_and_never_back() {
    let mut reading = Reading::open(&BOOK, None, LOW_COLUMN);
    reading.go((0, 165));
    reading.turn(Direction::Backward);
    reading.go((0, 185));
    assert!(reading.model.at_last_spread());
    let steps = [
        ((0, 170), (0, 185), (0, 185)),
        ((0, 190), (0, 190), (0, 185)),
        ((1, 3), (1, 3), (1, 3)),
        ((1, 1), (1, 3), (1, 3)),
        ((1, 17), (1, 17), (1, 3)),
    ];
    for (word, place, library) in steps {
        reading.model.hear(word.0, word.1, Some(word.1 + 1));
        assert_eq!(reading.model.percent(), percent_of(place), "{word:?}");
        reading.frame();
        assert_eq!(reading.library, stored(library.0, library.1), "{word:?}");
    }
    assert_eq!(at_quit(&mut reading.model), stored(1, 17));
    reading.use_shape((1, 5));
    assert!(shows_line(&reading.model, (1, 17)));
    reading.use_shape(LOW_COLUMN);
    assert!(reading.model.percent() < 100);
}

#[test]
fn a_bookmark_at_the_end_of_the_column_marks_the_top_line_while_the_voice_reads() {
    let same_view: fn(&mut Reading) = |_| {};
    for (what, new_layout) in [
        ("the same window", same_view),
        ("a new window size and back", |r| {
            r.resize(20);
            r.resize(10);
        }),
    ] {
        let mut reading = Reading::open(&BOOK, None, COLUMN);
        reading.go((1, 20));
        assert!(reading.model.at_last_spread());
        let top = reading.model.first_line_in_view();
        for word in 21..=31 {
            reading.model.hear(1, word, Some(word + 1));
            reading.frame();
        }
        new_layout(&mut reading);
        assert_eq!(reading.model.first_line_in_view(), top, "{what}");
        assert_eq!(reading.model.percent(), percent_of((1, 31)), "{what}");
        let Some(BookmarkToggle::Add(add)) = reading.model.begin_toggle_bookmark() else {
            panic!("{what}: a new bookmark");
        };
        let chapter = reading.model.doc.chapter_numbers[&add.position.chapter];
        assert_eq!(Some((chapter, add.position.offset)), top, "{what}");
    }
}

#[test]
fn the_voice_before_the_end_of_the_column_leaves_the_place() {
    let mut reading = Reading::open(&BOOK, None, LOW_COLUMN);
    reading.go((0, 45));
    reading.model.hear(0, 70, Some(74));
    reading.frame();
    assert_eq!(reading.library, stored(0, 45));
    assert_eq!(at_quit(&mut reading.model), None);
}
