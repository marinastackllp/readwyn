//! A time of a service after now is no time (`docs/security.md`, "Outbound connections").

use super::*;

fn at(text: &str) -> Timestamp {
    Timestamp::parse_rfc3339(text).unwrap()
}

fn remote(started: &str, read: &str, updated: &str) -> RemoteBook {
    RemoteBook {
        remote_id: "1001".to_owned(),
        work_id: None,
        review_id: Some("9001".to_owned()),
        isbn13: None,
        title: "Zoo Book".to_owned(),
        authors: Vec::new(),
        state: BookState {
            status: Some(ReadingStatus::Read),
            started_at: Some(at(started)),
            read_at: Some(at(read)),
            ..BookState::default()
        },
        updated_at: Some(at(updated)),
    }
}

#[test]
fn sec_a_time_after_now_is_no_time() {
    let now = at("2026-11-25T12:00:00Z");
    let book = remote(
        "9999-12-31T00:00:00Z",
        "9999-12-31T23:59:59Z",
        "2026-11-26T12:00:01Z",
    )
    .without_future_times(now);
    assert_eq!(book.state.started_at, None);
    assert_eq!(book.state.read_at, None);
    assert_eq!(book.updated_at, None);
    assert_eq!(book.state.status, Some(ReadingStatus::Read));
}

#[test]
fn a_time_a_little_after_now_still_counts() {
    // The clock of the service is an hour ahead: the change of the user on the service stays.
    let now = at("2026-11-25T12:00:00Z");
    let book = remote(
        "2026-11-25T12:30:00Z",
        "2026-11-25T13:00:00Z",
        "2026-11-26T12:00:00Z",
    )
    .without_future_times(now);
    assert_eq!(book.state.started_at, Some(at("2026-11-25T12:30:00Z")));
    assert_eq!(book.state.read_at, Some(at("2026-11-25T13:00:00Z")));
    assert_eq!(book.updated_at, Some(at("2026-11-26T12:00:00Z")));
}

#[test]
fn a_time_up_to_now_stays() {
    let now = at("2026-11-25T12:00:00Z");
    let book = remote(
        "2024-01-01T10:00:00Z",
        "2024-01-03T18:00:00Z",
        "2026-11-25T12:00:00Z",
    );
    assert_eq!(book.clone().without_future_times(now), book);
}

#[test]
fn sec_a_change_after_now_is_no_newer_change() {
    // The first sync stored the book; later the user changed it here. A remote change of
    // the year 9999 is no change, so the local state wins (rule 4 of `plan`).
    let now = at("2026-11-25T12:00:00Z");
    let synced = at("2026-11-20T12:00:00Z");
    let changed = at("2026-11-21T12:00:00Z");
    let local = BookState {
        status: Some(ReadingStatus::Read),
        shelves: vec!["zoo-shelf".to_owned()],
        ..BookState::default()
    };
    let book = remote(
        "9999-12-31T00:00:00Z",
        "9999-12-31T23:59:59Z",
        "9999-12-31T23:59:59Z",
    )
    .without_future_times(now);
    let plan = plan(&local, Some(changed), Some(&book), Some(synced), None);
    assert!(!plan.to_service.is_empty());
    assert!(plan.from_service.is_empty());
}
