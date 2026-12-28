use ryn_api::{ReadOutcome, ReadRecord, ReadingStatus, Timestamp};

#[test]
fn the_book_screen_gives_the_local_day_of_a_finish() {
    ryn_test_rules::own_process!();
    // SAFETY: the test has a process of its own, and no other thread reads the environment while
    // it changes.
    unsafe { std::env::set_var("TZ", "America/New_York") };

    let evening = Timestamp::parse_rfc3339("2025-12-31T21:00:00-05:00").unwrap();
    assert_eq!(
        evening,
        Timestamp::parse_rfc3339("2026-01-01T02:00:00Z").unwrap()
    );

    let read = ReadRecord {
        number: 1,
        started: None,
        finished: Some(evening),
        outcome: ReadOutcome::Finished,
        rating: None,
    };
    assert_eq!(
        ryn_view::book::read_dates(&read),
        "31\u{a0}Dec\u{a0}2025",
        "the read history of the book screen gives the UTC date of a finish, not the \
         day of this computer that Stats counts"
    );

    let choices = ryn_view::book::status_choices(Some(ReadingStatus::CurrentlyReading), evening);
    assert_eq!(
        choices[3].sub.as_deref(),
        Some("Finished today, 31\u{a0}Dec · progress to 100%"),
        "the status menu says that \"Read\" finishes the book on the UTC date of now"
    );
}
