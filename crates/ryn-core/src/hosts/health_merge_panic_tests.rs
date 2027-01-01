use ryn_api::calls::*;
use ryn_api::health::BookMerge;
use ryn_api::{BookId, ErrorKind, ReadOutcome, Timestamp};
use ryn_store::Event;

use crate::test_support::core;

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
        // With SQL, so the test does not depend on the checks of `append`.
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
        progress: None,
    };
    let error = core
        .as_health()
        .merge_books_of(&library, &merge)
        .unwrap_err();
    assert_eq!(error.kind, ErrorKind::Invalid);
    assert!(core.book(&library, BookId(2)).is_ok(), "book 2 stays");
}
