//! A read of a hostile log can have the largest read number. A status change then records
//! no new read: the next number does not exist, and the read of that number stays.

use super::*;

const BOOK: BookId = BookId(1);

fn last_read_finished() -> ReadingState {
    ReadingState {
        status: Some(ReadingStatus::Read),
        percent_read: Some(100.0),
        reads: vec![ReadRecord {
            number: u32::MAX,
            started: None,
            finished: Some(Timestamp(5)),
            outcome: ReadOutcome::Finished,
            rating: None,
        }],
        ..ReadingState::default()
    }
}

#[test]
fn starting_a_book_whose_read_has_the_largest_number_sets_the_status_without_a_new_read() {
    let events = status_events(
        BOOK,
        &last_read_finished(),
        Some(ReadingStatus::CurrentlyReading),
        Timestamp(9),
    );
    assert_eq!(
        events,
        [Event::StatusSet {
            book: BOOK,
            status: Some(ReadingStatus::CurrentlyReading),
        }]
    );
}

#[test]
fn abandoning_a_book_whose_read_has_the_largest_number_sets_the_status_without_a_new_read() {
    let events = status_events(
        BOOK,
        &last_read_finished(),
        Some(ReadingStatus::DidNotFinish),
        Timestamp(9),
    );
    assert_eq!(
        events,
        [Event::StatusSet {
            book: BOOK,
            status: Some(ReadingStatus::DidNotFinish),
        }]
    );
}
