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
fn a_book_whose_read_has_the_largest_number_gets_its_status_without_a_new_read() {
    for status in [ReadingStatus::CurrentlyReading, ReadingStatus::DidNotFinish] {
        let events = status_events(BOOK, &last_read_finished(), Some(status), Timestamp(9));
        assert_eq!(
            events,
            [Event::StatusSet {
                book: BOOK,
                status: Some(status),
                at: Some(Timestamp(9)),
            }]
        );
    }
}
