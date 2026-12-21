//! Tests of `device_sync.rs` that need its private functions: the labels of the review
//! rows and the device's reading values.

use super::*;

fn device_book(
    read_status: i64,
    percent_read: Option<f32>,
    last_read: Option<Timestamp>,
) -> DeviceBook {
    DeviceBook {
        path: "Books/Dune.epub".to_owned(),
        on_card: false,
        title: "Dune".to_owned(),
        attribution: None,
        read_status,
        percent_read,
        last_read,
        time_spent_seconds: None,
        rest_estimate_seconds: None,
        rating: None,
        in_database: true,
        content_id: "file:///mnt/onboard/Books/Dune.epub".to_owned(),
    }
}

#[test]
fn mut_a_device_state_has_its_device_label() {
    assert_eq!(state_label(ReadState::Unread), "Unread");
    assert_eq!(state_label(ReadState::Reading), "Reading");
    assert_eq!(state_label(ReadState::Finished), "Finished");
}

#[test]
fn mut_a_rating_shows_as_full_and_empty_stars() {
    assert_eq!(rating_label(5), "★★★★★");
    assert_eq!(rating_label(2), "★★☆☆☆");
    assert_eq!(rating_label(0), "☆☆☆☆☆");
}

#[test]
fn mut_time_read_shows_hours_and_minutes() {
    assert_eq!(time_label(0), "0 min");
    assert_eq!(time_label(1500), "25 min");
    assert_eq!(time_label(7200), "2 h");
    assert_eq!(time_label(3900), "1 h 5 min");
    assert_eq!(time_label(7260), "2 h 1 min");
}

#[test]
fn mut_the_reason_of_an_unplaced_highlight_names_the_cause() {
    assert_eq!(
        unplaced_reason("the book file is not on the device"),
        "Has no place in the copy on the device (the book file is not on the device)."
    );
}

#[test]
fn mut_a_book_opened_without_a_date_carries_its_state_and_progress() {
    // The Kobo reads the book (status 1) but has no time of the last reading.
    let reading = device_reading(&device_book(1, Some(30.0), None), false);
    assert_eq!(reading.state, Some(ReadState::Reading));
    assert_eq!(reading.progress.map(|p| p.percent), Some(30));
    assert_eq!(reading.progress.and_then(|p| p.last_read), None);
}

#[test]
fn mut_a_book_opened_with_a_date_only_carries_its_state() {
    // Status 0, but a time of the last reading: the book was opened.
    let at = Timestamp(1_790_000_000_000);
    let reading = device_reading(&device_book(0, None, Some(at)), false);
    assert_eq!(reading.state, Some(ReadState::Unread));
}

#[test]
fn mut_a_book_never_opened_carries_nothing_as_a_source() {
    let source = device_reading(&device_book(0, None, None), false);
    assert_eq!(source.state, None);
    assert_eq!(source.progress, None);
    // As a target, it is unread at 0 %.
    let target = device_reading(&device_book(0, None, None), true);
    assert_eq!(target.state, Some(ReadState::Unread));
    assert_eq!(target.progress.map(|p| p.percent), Some(0));
}

#[test]
fn an_update_row_never_shows_the_same_value_on_both_sides() {
    let day = |s: &str| Timestamp::parse_rfc3339(s);
    let progress = |percent, at: &str| Progress {
        percent,
        last_read: day(at),
    };
    // Another percent: the labels as before.
    assert_eq!(
        progress_labels(
            Some(progress(18, "2026-10-09T10:00:00Z")),
            progress(22, "2026-10-12T10:00:00Z"),
            None
        ),
        (Some("18%".to_owned()), "22%".to_owned())
    );
    // The same percent: the last-read dates tell the two apart. A line never breaks inside a
    // date: its parts join with no-break spaces.
    assert_eq!(
        progress_labels(
            Some(progress(100, "2026-10-09T10:00:00Z")),
            progress(100, "2026-10-12T10:00:00Z"),
            None
        ),
        (
            Some("100% · read 9\u{a0}Oct\u{a0}2026".to_owned()),
            "100% · read 12\u{a0}Oct\u{a0}2026".to_owned()
        )
    );
    // The same minute: the seconds tell the two times apart.
    let minutes = 35 * 3600 + 26 * 60;
    assert_eq!(
        time_labels(Some(minutes + 10), minutes + 40),
        (
            Some("35 h 26 min 10 s".to_owned()),
            "35 h 26 min 40 s".to_owned()
        )
    );
    assert_eq!(
        time_labels(Some(minutes), minutes + 120),
        (Some("35 h 26 min".to_owned()), "35 h 28 min".to_owned())
    );
}
