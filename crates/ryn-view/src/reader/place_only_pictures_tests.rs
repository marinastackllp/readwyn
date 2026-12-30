use super::end_of_book_rule_tests::{LAYOUTS, Reading};
use super::jump_before_a_frame_tests::at;
use super::*;

const PICTURES: [u32; 1] = [0];

#[test]
fn a_book_of_one_chapter_of_pictures_stores_its_end_as_the_end() {
    for shape in LAYOUTS {
        let mut reading = Reading::open(&PICTURES, None, shape);
        assert_eq!(reading.model.percent(), 0, "{shape:?}: the first page");
        reading.turn_to(|model| model.at_end_of_book());
        assert_eq!(reading.model.percent(), 100, "{shape:?}: the last page");
        assert_eq!(reading.library, at("c0.xhtml", 1), "{shape:?}");
        let again = Reading::open(&PICTURES, reading.library.clone(), shape);
        assert!(again.model.at_last_spread(), "{shape:?}: opens again");
        assert_eq!(again.model.percent(), 100, "{shape:?}: opens again");
    }
}

#[test]
fn the_end_key_shows_the_last_picture_of_a_book_of_one_chapter() {
    for shape in LAYOUTS {
        let mut reading = Reading::open(&PICTURES, None, shape);
        reading.go(reading.model.end_of_book(true));
        assert!(reading.model.at_last_spread(), "{shape:?}");
    }
}

#[test]
fn the_first_pictures_of_a_book_are_not_its_end() {
    for shape in LAYOUTS {
        let what = format!("{shape:?}");
        let mut reading = Reading::open(&PICTURES, None, shape);
        assert_ne!(reading.library, at("c0.xhtml", 1), "{what}: the open");
        reading.turn(Direction::Forward);
        reading.turn(Direction::Backward);
        assert_eq!(reading.model.percent(), 0, "{what}: the first page again");
        assert_eq!(reading.library, at("c0.xhtml", 0), "{what}");
        let again = Reading::open(&PICTURES, at("c0.xhtml", 0), shape);
        assert!(
            !again.model.at_last_spread(),
            "{what}: a place of the start"
        );
        assert_eq!(again.model.percent(), 0, "{what}: a place of the start");
    }
}

#[test]
fn a_book_that_ends_with_chapters_of_pictures_stores_its_end_by_the_chapter() {
    for shape in LAYOUTS {
        for lengths in [[0, 0], [40, 0]] {
            let mut reading = Reading::open(&lengths, None, shape);
            reading.turn_to(|model| model.at_end_of_book());
            let what = format!("{shape:?}, {lengths:?}");
            assert_eq!(reading.model.percent(), 100, "{what}");
            assert_eq!(reading.library, at("c1.xhtml", 0), "{what}");
        }
    }
}
