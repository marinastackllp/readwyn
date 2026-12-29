use ryn_api::{BookId, Timestamp};
use ryn_store::StepClock;
use ryn_store::cache::MAX_SECONDS;
use ryn_store::{Event, Store};

#[test]
fn sec_time_spent_overflow_keeps_reading_state_and_stats_loading() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let data = root.join("data");

    {
        let mut attacker = Store::open(
            &data,
            &root.join("attacker-cache/index.db"),
            StepClock::at(1_000, 0),
            "owner-1",
        )
        .unwrap();
        attacker
            .append(vec![Event::BookAdded {
                book: BookId(1),
                title: "Dune".into(),
                authors: vec!["Frank Herbert".into()],
                added_at: Timestamp(5),
            }])
            .unwrap();
        attacker
            .append(vec![
                Event::TimeSpentRecorded {
                    book: BookId(1),
                    seconds: i64::MAX as u64,
                    at: Timestamp(10),
                    device: None,
                },
                Event::ReadingTimeRecorded {
                    book: BookId(1),
                    started: Timestamp(20),
                    seconds: 1,
                    sample_words: 0,
                    sample_seconds: 0,
                    sample_pages: 0,
                },
            ])
            .unwrap();
    }

    let owner = Store::open(
        &data,
        &root.join("owner-cache/index.db"),
        StepClock::at(2_000, 0),
        "owner-1",
    )
    .unwrap();

    let state = owner.cache().reading_state(BookId(1)).unwrap().unwrap();
    assert_eq!(state.time_spent, Some(MAX_SECONDS));
    let books = owner.cache().stats_books().unwrap();
    assert_eq!(books[0].time_spent, MAX_SECONDS);
}
