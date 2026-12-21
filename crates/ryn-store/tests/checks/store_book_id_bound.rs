use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ryn_api::{BookId, Timestamp};
use ryn_store::cache::MAX_BOOK_ID;
use ryn_store::{Event, Store, SystemClock, log};

fn temp_root(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!(
        "ryn-store-hardening-{}-{}",
        std::process::id(),
        name
    ));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    root
}

fn added(book: u64, title: &str) -> Event {
    Event::BookAdded {
        book: BookId(book),
        title: title.into(),
        authors: vec!["Someone".into()],
        added_at: Timestamp(0),
    }
}

fn open(data: &Path, cache: &Path) -> Store {
    Store::open(data, cache, Arc::new(SystemClock), "owner-1").unwrap()
}

#[test]
fn sec_the_bound_of_book_ids_is_2_to_the_40() {
    assert_eq!(MAX_BOOK_ID, 1 << 40);
}

/// An attacker writes records with the book IDs `i64::MAX` and 2^40 + 1 into the log of
/// the library (for example through a synced library folder). The cache skips them, so
/// the owner's Mac still gives each new book its own ID.
#[test]
fn sec_a_huge_book_id_in_the_log_does_not_stop_new_books() {
    let root = temp_root("sec_a_huge_book_id_in_the_log_does_not_stop_new_books");
    let data = root.join("data");
    let segment = data.join("log/000001.jsonl");
    fs::create_dir_all(segment.parent().unwrap()).unwrap();
    let lines = [
        log::encode_line(1, Timestamp(0), "owner-1", &added(i64::MAX as u64, "Huge")),
        log::encode_line(2, Timestamp(0), "owner-1", &added(MAX_BOOK_ID + 1, "Above")),
        log::encode_line(
            3,
            Timestamp(0),
            "owner-1",
            &Event::BookRemoved {
                book: BookId(MAX_BOOK_ID + 1),
            },
        ),
    ];
    fs::write(&segment, lines.concat()).unwrap();

    let mut owner = open(&data, &root.join("owner-cache/index.db"));
    assert!(!owner.cache().book_exists(BookId(i64::MAX as u64)).unwrap());
    let first = owner.next_book_id().expect("the library takes a new book");
    assert_eq!(first, BookId(1));
    owner.append(vec![added(first.0, "First")]).unwrap();
    let second = owner
        .next_book_id()
        .expect("the library takes a second book");
    assert_eq!(second, BookId(2));
    assert!(owner.cache().book_exists(first).unwrap());

    owner.rebuild_cache().unwrap();
    assert_eq!(owner.next_book_id().unwrap(), BookId(2));
}

/// A book ID above the bound never reaches the log, and the ID after the bound is an
/// error, not a wrapped ID.
#[test]
fn sec_book_ids_stop_at_the_bound() {
    let root = temp_root("sec_book_ids_stop_at_the_bound");
    let data = root.join("data");
    let mut store = open(&data, &root.join("cache/index.db"));
    for book in [MAX_BOOK_ID + 1, i64::MAX as u64, i64::MAX as u64 + 1] {
        let refused = store.append(vec![added(book, "x")]);
        assert!(refused.is_err(), "append took the book ID {book}");
    }
    assert!(
        !data.join("log/000001.jsonl").exists(),
        "a refused record reached the log"
    );
    assert_eq!(store.next_book_id().unwrap(), BookId(1));

    store.append(vec![added(MAX_BOOK_ID, "Last")]).unwrap();
    assert!(store.cache().book_exists(BookId(MAX_BOOK_ID)).unwrap());
    assert!(
        store.next_book_id().is_err(),
        "next_book_id gave an ID after the bound"
    );
}
