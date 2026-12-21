//! A read of a hostile log can have the largest read number. A merge that adds a read to
//! such a book is refused: the next read has no number.

use std::sync::Arc;

use ryn_api::calls::*;
use ryn_api::health::BookMerge;
use ryn_api::{BookId, ErrorKind, ReadOutcome, Timestamp};
use ryn_store::Event;
use ryn_store::StepClock;

use crate::Core;

fn core(home: &std::path::Path) -> Core {
    let http = Arc::new(ryn_http::FakeHttp::new());
    Core::new(
        crate::config::Paths::for_home(home),
        crate::Services {
            clock: StepClock::at(1_800_000_000_000, 1),
            secrets: Arc::new(crate::MemorySecrets::default()),
            http: http.clone(),
            metadata_sources: crate::default_metadata_sources(http.clone(), None),
            sync_services: crate::default_sync_services(
                http,
                ryn_sync::DeveloperKey {
                    key: "k".into(),
                    secret: "s".into(),
                },
            ),
            dictionaries: ryn_dict::Dictionaries::default(),
            speaker: Arc::new(ryn_speech::Silent),
        },
    )
    .unwrap()
}

#[test]
fn a_merge_into_a_book_whose_read_has_the_largest_number_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let core = core(dir.path());
    let library = core.create_library("Reads").unwrap().id;
    core.with_store(&library, |store| {
        let mut events = Vec::new();
        for id in [1, 2] {
            events.push(Event::BookAdded {
                book: BookId(id),
                title: format!("Book {id}"),
                authors: vec!["Ann Writer".into()],
                added_at: Timestamp(1_700_000_000_000),
            });
        }
        events.push(Event::ReadSet {
            book: BookId(2),
            read: 1,
            started: None,
            finished: Some(Timestamp(1_700_000_100_000)),
            outcome: ReadOutcome::Finished,
            rating: None,
        });
        ryn_host::store::append(store, events)?;
        // The read of the hostile log goes into the cache with SQL, so the test does not
        // depend on the checks of `append`.
        store
            .cache()
            .connection()
            .execute(
                "INSERT INTO reads (book, number, started, finished, outcome, rating)
                 VALUES (1, ?1, NULL, 1700000000500, 'finished', NULL)",
                [i64::from(u32::MAX)],
            )
            .unwrap();
        Ok(())
    })
    .unwrap();
    let merge = BookMerge {
        keep: BookId(1),
        others: vec![BookId(2)],
        files: Vec::new(),
    };
    let error = core
        .as_health()
        .merge_books_of(&library, &merge)
        .unwrap_err();
    assert_eq!(error.kind, ErrorKind::Invalid);
    assert!(core.book(&library, BookId(2)).is_ok(), "book 2 stays");
}
