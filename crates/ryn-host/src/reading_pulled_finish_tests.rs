use super::*;

const BOOK: BookId = BookId(1);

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
        (Some(ReadingStatus::Read), Some(Timestamp(9))),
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
                at: Some(Timestamp(9)),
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
        (Some(ReadingStatus::Read), Some(Timestamp(9))),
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
    let reread = |rating| ReadRecord {
        started: Some(Timestamp(9)),
        ..read(1, None, Some(rating))
    };
    assert_eq!(
        rated(vec![reread(6), read(2, day, Some(6))]),
        [reread(8), read(2, day, Some(6))]
    );
}
