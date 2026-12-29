use ryn_api::{BookId, Timestamp};
use ryn_store::StepClock;
use ryn_store::cache::{MAX_SAMPLE_AMOUNT, MAX_SECONDS};
use ryn_store::{Event, Store};

#[test]
fn sec_reading_speed_survives_huge_sample_from_another_device() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let data = root.join("data");

    {
        let mut other = Store::open(
            &data,
            &root.join("other-cache/index.db"),
            StepClock::at(1_000, 0),
            "owner-1",
        )
        .unwrap();
        other
            .append(vec![
                Event::BookAdded {
                    book: BookId(1),
                    title: "Dune".into(),
                    authors: vec!["Frank Herbert".into()],
                    added_at: Timestamp(5),
                },
                Event::ReadingTimeRecorded {
                    book: BookId(1),
                    started: Timestamp(0),
                    seconds: 1,
                    sample_words: i64::MAX as u64,
                    sample_seconds: 1,
                    sample_pages: 0,
                },
            ])
            .unwrap();
    }

    let mut mine = Store::open(
        &data,
        &root.join("mine-cache/index.db"),
        StepClock::at(2_000, 0),
        "owner-1",
    )
    .unwrap();
    mine.append(vec![Event::ReadingTimeRecorded {
        book: BookId(1),
        started: Timestamp(1_500),
        seconds: 60,
        sample_words: 1,
        sample_seconds: 60,
        sample_pages: 0,
    }])
    .unwrap();

    assert_eq!(
        mine.cache().reading_speed().unwrap(),
        (MAX_SAMPLE_AMOUNT + 1, 61)
    );
}

#[test]
fn sec_comic_speed_survives_huge_sample_from_another_device() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let data = root.join("data");
    let mut other = Store::open(
        &data,
        &root.join("other-cache/index.db"),
        StepClock::at(1_000, 0),
        "owner-1",
    )
    .unwrap();
    let huge = |started: i64| Event::ReadingTimeRecorded {
        book: BookId(1),
        started: Timestamp(started),
        seconds: u64::MAX,
        sample_words: 0,
        sample_seconds: u64::MAX,
        sample_pages: u64::MAX,
    };
    other
        .append(vec![
            Event::BookAdded {
                book: BookId(1),
                title: "Saga".into(),
                authors: vec!["Brian K. Vaughan".into()],
                added_at: Timestamp(5),
            },
            huge(0),
            huge(1),
            huge(2),
        ])
        .unwrap();
    let (pages, seconds) = other.cache().comic_speed().unwrap();
    assert!(pages > 0, "the pages of the samples count");
    assert!(
        seconds
            .checked_mul(1000)
            .is_some_and(|ms| ms <= i64::MAX as u64),
        "the seconds of the comic speed do not fit in milliseconds: {seconds}"
    );
    let state = other.cache().reading_state(BookId(1)).unwrap().unwrap();
    assert_eq!(state.time_in_reader, MAX_SECONDS);
}
