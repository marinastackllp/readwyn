use super::end_of_book_rule_tests::{
    Act, BOOK, COLUMN, LAYOUTS, LOW_COLUMN, ONE, Reading, Shape, TWO,
};
use super::jump_before_a_frame_tests::{Stored, at, at_quit};
use super::*;

/// The last line of `BOOK` ends this many characters before the end of the last chapter.
const HIDDEN: [u32; 2] = [1, 15];
const FAR: (u32, u32) = (0, 5);

fn open(hidden: u32, stored: Stored, shape: Shape) -> Reading {
    Reading::open_hidden(&BOOK, hidden, stored, shape, true)
}

fn read_to_the_end(hidden: u32, shape: Shape) -> Reading {
    let mut reading = open(hidden, None, shape);
    reading.go((0, 150));
    reading.turn_to(|model| model.at_end_of_book());
    reading
}

#[test]
fn a_book_with_text_after_its_last_line_stays_read_when_it_opens_again() {
    for hidden in HIDDEN {
        for shape in [TWO, ONE, COLUMN, LOW_COLUMN] {
            let what = format!("{hidden} characters, {shape:?}");
            let mut reading = read_to_the_end(hidden, shape);
            reading.assert_read(true, &what);
            for layout in LAYOUTS {
                let what = format!("{what}, opens again in {layout:?}");
                let mut again = open(hidden, reading.library.clone(), layout);
                again.assert_read(true, &what);
                for new in LAYOUTS {
                    again.use_shape(new);
                    again.assert_read(true, &format!("{what}, then {new:?}"));
                }
                assert_eq!(at_quit(&mut again.model), None, "{what}: no move");
            }
        }
    }
}

#[test]
fn each_way_that_keeps_a_book_read_keeps_it_with_text_after_its_last_line() {
    let ways: [(&str, Act); 4] = [
        ("the End key", |r| r.go((1, 40))),
        ("a look, Back", |r| {
            r.look(FAR);
            r.back();
        }),
        ("a jump, Back", |r| {
            r.contents(FAR);
            r.back();
        }),
        ("a look, a new layout, Back", |r| {
            r.look(FAR);
            r.use_shape((1, 20));
            r.back();
        }),
    ];
    for hidden in HIDDEN {
        for shape in [TWO, ONE, COLUMN, LOW_COLUMN] {
            for (way, act) in ways {
                for opens_again in [false, true] {
                    let what = format!("{hidden}, {shape:?}, {way}, {opens_again}");
                    let mut reading = if opens_again {
                        open(hidden, at("c1.xhtml", 40), shape)
                    } else {
                        read_to_the_end(hidden, shape)
                    };
                    act(&mut reading);
                    reading.assert_read(true, &what);
                }
            }
        }
    }
}

#[test]
fn a_page_before_the_last_one_is_not_the_end_with_text_after_the_last_line() {
    for hidden in HIDDEN {
        let mut reading = read_to_the_end(hidden, ONE);
        reading.turn(Direction::Backward);
        reading.assert_read(false, &format!("{hidden}: a page back"));
        let mut reading = open(hidden, None, ONE);
        reading.go((1, 40 - hidden - 1));
        reading.assert_read(false, &format!("{hidden}: a jump to the last page"));
    }
}
