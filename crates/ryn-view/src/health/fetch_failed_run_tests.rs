//! The end of a run of "Fetch missing details" that failed: what it found before the fault
//! stays for the review, and the error stays the only message of a run that found nothing.

use ryn_api::health::KeptDetails;
use ryn_api::{ApiError, BookId};

use super::*;

const RUN: JobId = JobId(1);

fn run() -> FetchDetails {
    FetchDetails {
        job: Some(RUN),
        library: Some(LibraryId("home".into())),
        ..FetchDetails::default()
    }
}

/// A run of 6 books that found the ISBN of the first book.
fn found() -> FoundDetails {
    FoundDetails {
        job: Some(RUN),
        books: 6,
        changes: vec![DetailsChange {
            book: BookId(1),
            title: "Frankenstein".into(),
            authors: vec!["Mary Shelley".into()],
            thumb: None,
            fields: vec![FoundField {
                field: DetailField::Isbn,
                value: FoundValue::Text("9780141439471".into()),
                source: "openlibrary".into(),
                source_name: "Open Library".into(),
            }],
        }],
        kept: Vec::new(),
    }
}

#[test]
fn a_failed_run_shows_what_it_found_for_the_review() {
    let mut run = run();
    run.apply_found_of_failed(Ok(found()), RUN);
    assert!(run.shows_found(Some(&LibraryId("home".into()))));
    assert!(!run.found_nothing());
    let request = run.save_request().expect("a review to save");
    assert_eq!((request.job, request.picks.len()), (RUN, 1));
}

#[test]
fn a_failed_run_without_a_value_ends_without_a_notice() {
    let nothing = FoundDetails {
        changes: Vec::new(),
        kept: vec![KeptDetails {
            book: BookId(1),
            title: "Walden".into(),
            reason: DetailsKept::NotFound,
        }],
        ..found()
    };
    // A server that started again has no such run.
    for reply in [Ok(nothing), Err(ApiError::not_found("no such run"))] {
        let mut run = run();
        run.apply_found_of_failed(reply, RUN);
        assert_eq!(run, FetchDetails::default());
    }
}

#[test]
fn the_reply_of_an_older_failed_run_changes_nothing() {
    for reply in [Ok(found()), Err(ApiError::not_found("no such run"))] {
        let mut run = run();
        run.apply_found_of_failed(reply, JobId(2));
        assert_eq!(run, self::run());
    }
}
