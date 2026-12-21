use std::path::PathBuf;

use ryn_api::{BookId, Timestamp};
use ryn_store::StepClock;
use ryn_store::{Event, Store};

fn temp_root(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("ryn-hardening-{}-{}", std::process::id(), name));
    std::fs::create_dir_all(&root).unwrap();
    root
}

#[test]
fn sec_reading_speed_survives_huge_sample_from_another_device() {
    let root = temp_root("sec_s43_0");
    let data = root.join("data");

    // Another device of the shared library folder writes a well-formed record with a
    // sample of i64::MAX words.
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

    // The owner opens the library and reads a little: one more sample of 1 word.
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

    // The reading speed feeds the book screen of every ebook. It must still answer.
    let speed = mine.cache().reading_speed();
    assert!(
        speed.is_ok(),
        "reading_speed failed after a huge sample in the log: {:?}",
        speed.err()
    );
}

/// The same for the pages of a comic: a sample of u64::MAX pages and seconds is capped,
/// and the sums of the comic speed still answer with values that a caller can turn
/// into milliseconds.
#[test]
fn sec_comic_speed_survives_huge_sample_from_another_device() {
    let root = temp_root("sec_s43_0_comic");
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
    let state = other.cache().reading_state(BookId(1));
    assert!(state.is_ok(), "the reading state fails: {state:?}");
}
