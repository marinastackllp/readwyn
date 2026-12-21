use std::path::PathBuf;

use ryn_api::{BookId, Timestamp};
use ryn_store::StepClock;
use ryn_store::{Event, Store};

fn temp_root(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!(
        "ryn-store-hardening-{}-{}",
        std::process::id(),
        name
    ));
    std::fs::create_dir_all(&root).unwrap();
    root
}

#[test]
fn sec_time_spent_overflow_keeps_reading_state_and_stats_loading() {
    let root = temp_root("sec_s43_2");
    let data = root.join("data");

    // The attacker's device writes well-formed records: a total time of i64::MAX
    // seconds, then one second read in the reader. The sum overflows in SQLite.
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
        // A refusal of these records is safe too; the rest of the test still applies.
        let _ = attacker.append(vec![
            Event::TimeSpentRecorded {
                book: BookId(1),
                seconds: i64::MAX as u64,
                at: Timestamp(10),
            },
            Event::ReadingTimeRecorded {
                book: BookId(1),
                started: Timestamp(20),
                seconds: 1,
                sample_words: 0,
                sample_seconds: 0,
                sample_pages: 0,
            },
        ]);
    }

    // The owner's Mac opens the shared library folder.
    let opened = Store::open(
        &data,
        &root.join("owner-cache/index.db"),
        StepClock::at(2_000, 0),
        "owner-1",
    );
    let owner = match opened {
        Ok(store) => store,
        Err(e) => panic!("the library does not open after the overflow of time_spent: {e:?}"),
    };

    let state = owner.cache().reading_state(BookId(1));
    assert!(
        state.is_ok(),
        "the reading state of the book fails after the overflow of time_spent \
         (the column holds a REAL): {state:?}"
    );

    let books = owner.cache().stats_books();
    assert!(
        books.is_ok(),
        "the statistics of the whole library fail after the overflow of time_spent \
         (the column holds a REAL): {:?}",
        books.err()
    );
}
