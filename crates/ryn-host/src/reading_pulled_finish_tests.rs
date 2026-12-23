//! A pulled finish with a new rating closes the read with the new rating in one record.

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
        Some(Timestamp(9)),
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

/// A pulled finish without a day keeps its rating on its own read: an earlier read that has
/// a day is not the read that ended now.
#[test]
fn a_pulled_finish_without_a_day_leaves_the_rating_of_an_earlier_read() {
    let read = |number, finished, outcome, rating| ReadRecord {
        number,
        started: Some(Timestamp(5)),
        finished,
        outcome,
        rating,
    };
    let state = ReadingState {
        status: Some(ReadingStatus::CurrentlyReading),
        rating: Some(6),
        reads: vec![
            read(1, Some(Timestamp(7)), ReadOutcome::Finished, Some(6)),
            read(2, None, ReadOutcome::InProgress, None),
        ],
        ..ReadingState::default()
    };
    let events = status_and_rating_events(
        BOOK,
        &state,
        Some(ReadingStatus::Read),
        Timestamp(9),
        None,
        Some(8),
        Timestamp(10),
    )
    .unwrap();
    assert_eq!(
        with_reads(&state, &events).reads,
        [
            read(1, Some(Timestamp(7)), ReadOutcome::Finished, Some(6)),
            read(2, None, ReadOutcome::Finished, Some(8)),
        ]
    );
}

/// A new rating of a finished book goes to the read that ended last, also if no one knows
/// the day of its end. An older read without a day does not take it from a later read.
#[test]
fn a_rating_after_a_finish_without_a_day_goes_to_that_read() {
    let read = |number, finished, rating| ReadRecord {
        number,
        started: None,
        finished,
        outcome: ReadOutcome::Finished,
        rating,
    };
    let rated = |reads: Vec<ReadRecord>| {
        let state = ReadingState {
            status: Some(ReadingStatus::Read),
            rating: Some(6),
            reads,
            ..ReadingState::default()
        };
        let events = rating_events(BOOK, &state, Some(8), Timestamp(10)).unwrap();
        with_reads(&state, &events).reads
    };
    let day = Some(Timestamp(7));
    assert_eq!(
        rated(vec![read(1, day, Some(6)), read(2, None, Some(6))]),
        [read(1, day, Some(6)), read(2, None, Some(8))]
    );
    assert_eq!(
        rated(vec![read(1, None, Some(6)), read(2, day, Some(6))]),
        [read(1, None, Some(6)), read(2, day, Some(8))]
    );
}
