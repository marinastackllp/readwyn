//! A pulled finish with a new rating closes the read with the new rating in one record
//! (`docs/features.md`, row 2).

use super::*;

const BOOK: BookId = BookId(1);

/// The read that the pull finishes gets the pulled rating in its closing record. No
/// second record corrects it afterwards, so the log gets one `ReadSet`, not two.
#[test]
fn mut_a_pulled_finish_closes_the_read_with_the_pulled_rating() {
    let state = ReadingState {
        status: Some(ReadingStatus::CurrentlyReading),
        rating: Some(6),
        percent_read: Some(100.0),
        reads: vec![ReadRecord {
            number: 1,
            started: Some(Timestamp(5)),
            finished: None,
            outcome: ReadOutcome::InProgress,
            rating: None,
        }],
        ..ReadingState::default()
    };

    let events = status_and_rating_events(
        BOOK,
        &state,
        Some(ReadingStatus::Read),
        Timestamp(9),
        Some(8),
        Timestamp(10),
    )
    .unwrap();

    assert_eq!(
        events,
        vec![
            Event::StatusSet {
                book: BOOK,
                status: Some(ReadingStatus::Read),
            },
            Event::ReadSet {
                book: BOOK,
                read: 1,
                started: Some(Timestamp(5)),
                finished: Some(Timestamp(9)),
                outcome: ReadOutcome::Finished,
                rating: Some(8),
            },
            Event::RatingSet {
                book: BOOK,
                rating: Some(8),
                at: Timestamp(10),
            },
        ]
    );
}
