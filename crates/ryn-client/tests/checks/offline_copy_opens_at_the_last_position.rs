use ryn_api::calls::*;
use ryn_api::{Level, ReadingPosition};

use crate::two_computers::{Computer, is_connected, small_book};

#[test]
fn a_kept_book_opens_at_its_last_position_and_keeps_the_progress() {
    let (a, b) = (Computer::new(), Computer::new());
    let (library, book) = a.library_with(&small_book("The Long Road"));
    b.pair_with(&a, Level::Reading);
    let reader = a.client.open_reader(&library, book).unwrap();
    let last = ReadingPosition {
        block: 2,
        ..ReadingPosition::new(reader.chapters[1].clone(), 1)
    };
    a.client
        .set_reading_position(&library, book, &last)
        .unwrap();
    a.client.close_reader(&library, book).unwrap();
    let before = a.client.book(&library, book).unwrap().row.percent_read;
    assert!(before > Some(0.0), "{before:?}");
    b.client
        .set_available_offline(&library, book, true)
        .unwrap();

    let away = a.go_away();
    let copy = b.client.open_reader(&library, book).unwrap();
    assert_eq!(copy.position, Some(last.clone()));
    let next = ReadingPosition {
        offset: 2,
        block: 3,
        ..last
    };
    let mark = b.client.add_bookmark(&library, book, &next).unwrap();
    assert_eq!(mark.position, next);
    b.client
        .set_reading_position(&library, book, &next)
        .unwrap();
    b.client.close_reader(&library, book).unwrap();

    let again = away.come_back();
    assert!(is_connected(&b.client));
    let core = again.core();
    assert_eq!(core.open_position(&library, book).unwrap(), Some(next));
    assert_eq!(core.book(&library, book).unwrap().bookmarks, [mark]);
    let after = core.book(&library, book).unwrap().row.percent_read;
    assert!(after >= before, "from {before:?} to {after:?}");
}
