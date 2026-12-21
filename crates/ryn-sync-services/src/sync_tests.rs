use super::*;
use ryn_api::ReadRecord;
use ryn_host::zone::Fixed;

const BOOK: BookId = BookId(1);

fn read(number: u32, outcome: ReadOutcome, rating: Option<u8>) -> ReadRecord {
    ReadRecord {
        number,
        started: Some(Timestamp(1_000)),
        finished: (outcome != ReadOutcome::InProgress).then_some(Timestamp(2_000)),
        outcome,
        rating,
    }
}

/// The rating of each read after `events`: the last `ReadSet` of a read wins.
fn read_ratings(state: &ReadingState, events: &[Event]) -> Vec<(u32, Option<u8>)> {
    let mut out: Vec<(u32, Option<u8>)> =
        state.reads.iter().map(|r| (r.number, r.rating)).collect();
    for event in events {
        if let Event::ReadSet { read, rating, .. } = event {
            match out.iter_mut().find(|(n, _)| n == read) {
                Some(entry) => entry.1 = *rating,
                None => out.push((*read, *rating)),
            }
        }
    }
    out
}

fn pulled_read(rating: u8) -> BookState {
    BookState {
        status: Some(ReadingStatus::Read),
        rating: Some(rating),
        read_at: Some(Timestamp(5_000)),
        ..BookState::default()
    }
}

#[test]
fn a_pulled_finish_gives_its_rating_to_the_read_that_it_closes() {
    let state = ReadingState {
        status: Some(ReadingStatus::CurrentlyReading),
        rating: Some(4),
        reads: vec![read(1, ReadOutcome::InProgress, None)],
        ..ReadingState::default()
    };
    let events = pull_events(
        BOOK,
        &state,
        &pulled_read(8),
        None,
        Timestamp(9_000),
        &Fixed(0),
    )
    .unwrap();
    assert_eq!(read_ratings(&state, &events), [(1, Some(8))]);
}

#[test]
fn a_pulled_finish_leaves_the_rating_of_an_earlier_read() {
    let state = ReadingState {
        status: Some(ReadingStatus::ToRead),
        rating: Some(6),
        reads: vec![read(1, ReadOutcome::Finished, Some(6))],
        ..ReadingState::default()
    };
    let events = pull_events(
        BOOK,
        &state,
        &pulled_read(10),
        None,
        Timestamp(9_000),
        &Fixed(0),
    )
    .unwrap();
    assert_eq!(read_ratings(&state, &events), [(1, Some(6)), (2, Some(10))]);
}

#[test]
fn a_pulled_rating_keeps_a_corrected_finish_date() {
    let state = ReadingState {
        status: Some(ReadingStatus::Read),
        rating: Some(6),
        reads: vec![read(1, ReadOutcome::Finished, Some(6))],
        ..ReadingState::default()
    };
    let pulled = BookState {
        read_at: Some(Timestamp(400_000_000)),
        ..pulled_read(8)
    };
    let events = pull_events(BOOK, &state, &pulled, None, Timestamp(9_000), &Fixed(0)).unwrap();
    let last = events
        .iter()
        .rev()
        .find_map(|e| match e {
            Event::ReadSet {
                finished, rating, ..
            } => Some((*finished, *rating)),
            _ => None,
        })
        .unwrap();
    assert_eq!(last, (Some(Timestamp(400_000_000)), Some(8)));
}
