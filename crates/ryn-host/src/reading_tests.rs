use super::*;

const BOOK: BookId = BookId(1);

fn at(n: i64) -> Timestamp {
    Timestamp(n)
}

#[test]
fn same_status_writes_nothing() {
    let state = ReadingState {
        status: Some(ReadingStatus::Read),
        ..ReadingState::default()
    };
    assert!(status_events(BOOK, &state, Some(ReadingStatus::Read), at(1)).is_empty());
}

#[test]
fn starting_opens_a_read_and_finishing_closes_it() {
    let state = ReadingState::default();
    let events = status_events(BOOK, &state, Some(ReadingStatus::CurrentlyReading), at(5));
    assert_eq!(
        events[1],
        Event::ReadSet {
            book: BOOK,
            read: 1,
            started: Some(at(5)),
            finished: None,
            outcome: ReadOutcome::InProgress,
            rating: None,
        }
    );
    let reading = ReadingState {
        status: Some(ReadingStatus::CurrentlyReading),
        reads: vec![ReadRecord {
            number: 1,
            started: Some(at(5)),
            finished: None,
            outcome: ReadOutcome::InProgress,
            rating: None,
        }],
        ..ReadingState::default()
    };
    let events = status_events(BOOK, &reading, Some(ReadingStatus::Read), at(9));
    assert_eq!(
        events,
        [
            Event::StatusSet {
                book: BOOK,
                status: Some(ReadingStatus::Read)
            },
            Event::ReadSet {
                book: BOOK,
                read: 1,
                started: Some(at(5)),
                finished: Some(at(9)),
                outcome: ReadOutcome::Finished,
                rating: None,
            },
            Event::ProgressRecorded {
                book: BOOK,
                percent: 100.0,
                at: at(9),
                source: None,
            },
        ]
    );
}

#[test]
fn rereading_starts_a_second_read() {
    let finished = ReadingState {
        status: Some(ReadingStatus::Read),
        percent_read: Some(100.0),
        reads: vec![ReadRecord {
            number: 1,
            started: None,
            finished: Some(at(2)),
            outcome: ReadOutcome::Finished,
            rating: None,
        }],
        ..ReadingState::default()
    };
    let events = status_events(
        BOOK,
        &finished,
        Some(ReadingStatus::CurrentlyReading),
        at(10),
    );
    assert!(matches!(events[1], Event::ReadSet { read: 2, .. }));
    // A status from a sync (a device or a reading service) keeps the progress.
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, Event::ProgressRecorded { .. }))
    );
}

/// "Reading" in the app on a book read to its end starts the new read at 0 %: the status
/// menu says so ("Starts a new read · progress to 0%").
#[test]
fn rereading_from_the_app_starts_at_zero() {
    let finished = ReadingState {
        status: Some(ReadingStatus::Read),
        percent_read: Some(100.0),
        reads: vec![ReadRecord {
            number: 1,
            started: None,
            finished: Some(at(2)),
            outcome: ReadOutcome::Finished,
            rating: None,
        }],
        ..ReadingState::default()
    };
    let reading = Some(ReadingStatus::CurrentlyReading);
    let events = app_status_events(BOOK, &finished, reading, at(10));
    assert!(matches!(events[1], Event::ReadSet { read: 2, .. }));
    assert_eq!(
        events.last(),
        Some(&Event::ProgressRecorded {
            book: BOOK,
            percent: 0.0,
            at: at(10),
            source: None,
        })
    );
    // A book that is not read to its end keeps its progress: a reread of a book with
    // the status Read that the reader moved to 3 %.
    let moved = ReadingState {
        percent_read: Some(3.0),
        ..finished.clone()
    };
    let events = app_status_events(BOOK, &moved, reading, at(10));
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, Event::ProgressRecorded { .. }))
    );
    // Another status keeps the progress, and the same status writes nothing.
    let events = app_status_events(BOOK, &finished, Some(ReadingStatus::ToRead), at(10));
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, Event::ProgressRecorded { .. }))
    );
    let at_end = ReadingState {
        status: Some(ReadingStatus::CurrentlyReading),
        percent_read: Some(100.0),
        ..ReadingState::default()
    };
    assert!(app_status_events(BOOK, &at_end, reading, at(10)).is_empty());
}

#[test]
fn abandoning_without_an_open_read_records_one() {
    let events = status_events(
        BOOK,
        &ReadingState::default(),
        Some(ReadingStatus::DidNotFinish),
        at(3),
    );
    assert!(matches!(
        events[1],
        Event::ReadSet {
            read: 1,
            started: None,
            outcome: ReadOutcome::Abandoned,
            ..
        }
    ));
    assert_eq!(events.len(), 2);
}

#[test]
fn a_shelf_name_has_at_most_max_shelf_name_bytes() {
    let state = ReadingState::default();
    let longest = "s".repeat(MAX_SHELF_NAME);
    assert_eq!(
        shelf_events(BOOK, &state, &longest, true).unwrap(),
        [Event::ShelfAdded {
            book: BOOK,
            shelf: longest.clone(),
        }]
    );
    // The limit applies to the trimmed name.
    assert!(check_shelf_name(&format!("  {longest}  ")).is_ok());
    let too_long = "s".repeat(MAX_SHELF_NAME + 1);
    assert!(shelf_events(BOOK, &state, &too_long, true).is_err());
    assert!(shelf_events(BOOK, &state, &too_long, false).is_err());
    assert!(check_shelf_name("   ").is_err());
    assert!(check_shelf_name("read").is_err());
    assert_eq!(check_shelf_name(" owned ").unwrap(), "owned");
}

#[test]
fn a_review_has_at_most_max_review_bytes() {
    assert!(check_review(None).is_ok());
    assert!(check_review(Some(&"r".repeat(MAX_REVIEW))).is_ok());
    assert!(check_review(Some(&"r".repeat(MAX_REVIEW + 1))).is_err());
}

#[test]
fn exclusive_names_are_not_shelves() {
    let state = ReadingState::default();
    assert!(shelf_events(BOOK, &state, "read", true).is_err());
    assert_eq!(shelf_events(BOOK, &state, "owned", true).unwrap().len(), 1);
    assert!(
        shelf_events(BOOK, &state, "owned", false)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn progress_is_written_only_if_it_changed() {
    let state = ReadingState {
        percent_read: Some(42.0),
        ..ReadingState::default()
    };
    assert!(
        progress_events(BOOK, &state, 42.0, at(1), false)
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        progress_events(BOOK, &state, 43.0, at(1), false)
            .unwrap()
            .len(),
        1
    );
    assert!(progress_events(BOOK, &state, 101.0, at(1), false).is_err());
}

#[test]
fn ratings_are_quarter_stars() {
    let state = ReadingState::default();
    assert!(rating_events(BOOK, &state, Some(21), at(1)).is_err());
    assert!(rating_events(BOOK, &state, Some(0), at(1)).is_err());
    assert!(rating_events(BOOK, &state, None, at(1)).unwrap().is_empty());
    assert_eq!(
        rating_events(BOOK, &state, Some(15), at(1)).unwrap().len(),
        1
    );
}

fn read(number: u32, outcome: ReadOutcome, rating: Option<u8>) -> ReadRecord {
    ReadRecord {
        number,
        started: Some(at(1)),
        finished: (outcome != ReadOutcome::InProgress).then(|| at(2)),
        outcome,
        rating,
    }
}

#[test]
fn a_finished_read_takes_the_rating_of_the_book() {
    let reading = ReadingState {
        status: Some(ReadingStatus::CurrentlyReading),
        rating: Some(8),
        reads: vec![read(1, ReadOutcome::InProgress, None)],
        ..ReadingState::default()
    };
    let events = status_events(BOOK, &reading, Some(ReadingStatus::Read), at(9));
    assert!(matches!(
        events[1],
        Event::ReadSet {
            read: 1,
            outcome: ReadOutcome::Finished,
            rating: Some(8),
            ..
        }
    ));
    // An abandoned read has no rating.
    let events = status_events(BOOK, &reading, Some(ReadingStatus::DidNotFinish), at(9));
    assert!(matches!(
        events[1],
        Event::ReadSet {
            outcome: ReadOutcome::Abandoned,
            rating: None,
            ..
        }
    ));
}

#[test]
fn a_rating_of_a_finished_book_goes_to_its_last_read() {
    let finished = ReadingState {
        status: Some(ReadingStatus::Read),
        rating: Some(6),
        reads: vec![
            read(1, ReadOutcome::Finished, Some(10)),
            read(2, ReadOutcome::Finished, Some(6)),
        ],
        ..ReadingState::default()
    };
    let events = rating_events(BOOK, &finished, Some(7), at(4)).unwrap();
    assert_eq!(
        events,
        [
            Event::RatingSet {
                book: BOOK,
                rating: Some(7),
                at: at(4)
            },
            Event::ReadSet {
                book: BOOK,
                read: 2,
                started: Some(at(1)),
                finished: Some(at(2)),
                outcome: ReadOutcome::Finished,
                rating: Some(7),
            },
        ]
    );
    // While the book is read again, a rating stays with the book until that read
    // finishes.
    let again = ReadingState {
        status: Some(ReadingStatus::CurrentlyReading),
        reads: vec![
            read(1, ReadOutcome::Finished, Some(10)),
            read(2, ReadOutcome::InProgress, None),
        ],
        ..finished
    };
    assert_eq!(
        rating_events(BOOK, &again, Some(9), at(5)).unwrap().len(),
        1
    );
}

#[test]
fn the_spoiler_flag_is_written_only_if_it_changed() {
    let state = ReadingState::default();
    assert!(spoiler_events(BOOK, &state, false, at(1)).is_empty());
    assert_eq!(
        spoiler_events(BOOK, &state, true, at(1)),
        [Event::ReviewSpoilersSet {
            book: BOOK,
            spoilers: true,
            at: at(1)
        }]
    );
}

#[test]
fn blank_review_clears_it() {
    let state = ReadingState {
        review: Some("Good".into()),
        ..ReadingState::default()
    };
    assert_eq!(
        review_events(BOOK, &state, Some("  ".into()), at(1)),
        [Event::ReviewSet {
            book: BOOK,
            review: None,
            at: at(1)
        }]
    );
    assert!(review_events(BOOK, &state, Some(" Good ".into()), at(1)).is_empty());
}

#[test]
fn the_page_is_printed_estimated_or_a_percentage() {
    let at = |position: f32, print_page: Option<&str>| AnnotationLocation {
        position,
        print_page: print_page.map(str::to_owned),
    };
    assert_eq!(
        page_number(&at(0.5, Some("xii")), Some(300)),
        PageNumber::Print("xii".into())
    );
    assert_eq!(
        page_number(&at(0.5, None), Some(300)),
        PageNumber::Estimated { page: 151, of: 300 }
    );
    assert_eq!(
        page_number(&at(0.0, None), Some(300)),
        PageNumber::Estimated { page: 1, of: 300 }
    );
    assert_eq!(
        page_number(&at(1.0, None), Some(300)),
        PageNumber::Estimated { page: 300, of: 300 }
    );
    assert_eq!(page_number(&at(0.375, None), None), PageNumber::Percent(37));
    assert_eq!(
        page_number(&at(0.375, None), Some(0)),
        PageNumber::Percent(37)
    );
}
