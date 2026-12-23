//! A rebuild of the cache that fails (`docs/storage.md`, "Write order"): the cache keeps its
//! books, and no new book takes the ID of another book.

use ryn_api::{BookQuery, SortKey};

use super::*;
use crate::StepClock;

struct Dirs {
    _root: tempfile::TempDir,
    data: PathBuf,
    cache: PathBuf,
}

fn dirs() -> Dirs {
    let root = tempfile::tempdir().unwrap();
    Dirs {
        data: root.path().join("data"),
        cache: root.path().join("cache/index.db"),
        _root: root,
    }
}

fn open(d: &Dirs) -> Store {
    Store::open(&d.data, &d.cache, StepClock::at(1_000_000, 1000), "owner-1").unwrap()
}

fn added(book: BookId, title: &str) -> Event {
    Event::BookAdded {
        book,
        title: title.into(),
        authors: vec!["Somebody".into()],
        added_at: Timestamp(book.0 as i64),
    }
}

fn titles(store: &Store) -> Vec<String> {
    let query = BookQuery {
        sort: SortKey::Title,
        ..BookQuery::default()
    };
    store
        .cache()
        .list_books(&query, store.blobs())
        .unwrap()
        .into_iter()
        .map(|b| b.title)
        .collect()
}

/// From now on, the cache takes no record, as on a full disk: a delete still works.
fn refuse_records(d: &Dirs) {
    rusqlite::Connection::open(&d.cache)
        .unwrap()
        .execute_batch(
            "CREATE TRIGGER refuse BEFORE INSERT ON applied
             BEGIN SELECT RAISE(ABORT, 'injected: the cache takes no record'); END",
        )
        .unwrap();
}

fn take_records(d: &Dirs) {
    rusqlite::Connection::open(&d.cache)
        .unwrap()
        .execute_batch("DROP TRIGGER refuse")
        .unwrap();
}

/// The rebuild at the end of a compaction fails. The library still shows its books, and a
/// book that the user adds then does not take the place of the first book in the log.
#[test]
fn a_compaction_whose_rebuild_fails_keeps_the_books() {
    let d = dirs();
    let mut store = open(&d);
    store
        .append(vec![
            added(BookId(1), "Dune"),
            added(BookId(2), "Emma"),
            added(BookId(3), "Gone"),
            Event::BookRemoved { book: BookId(3) },
        ])
        .unwrap();

    refuse_records(&d);
    assert!(store.compact().is_err());
    assert_eq!(titles(&store), ["Dune", "Emma"], "after the failed rebuild");

    take_records(&d);
    let book = store.next_book_id().unwrap();
    store.append(vec![added(book, "Frankenstein")]).unwrap();
    assert_eq!(titles(&store), ["Dune", "Emma", "Frankenstein"]);
    drop(store);
    assert_eq!(titles(&open(&d)), ["Dune", "Emma", "Frankenstein"]);
}

/// The rebuild at the end of a compaction fails, and the user starts the compaction again
/// without a new start of the app: it deletes the files of the removed books.
#[test]
fn a_compaction_after_one_whose_rebuild_failed_deletes_the_blobs() {
    let d = dirs();
    let mut store = open(&d);
    let blob = store.put_blob_bytes(b"epub", "epub").unwrap();
    store
        .append(vec![
            added(BookId(1), "Gone"),
            Event::FormatAdded {
                book: BookId(1),
                format: ryn_api::Format::Epub,
                blob: blob.clone(),
                size: 4,
                original_name: None,
            },
            added(BookId(2), "Kept"),
            Event::BookRemoved { book: BookId(1) },
        ])
        .unwrap();

    refuse_records(&d);
    assert!(store.compact().is_err());
    take_records(&d);
    // A change in between rebuilds the cache, and then no book is removed any more.
    store.append(vec![added(BookId(3), "New")]).unwrap();
    assert_eq!(store.compact().unwrap().blobs_deleted, 1);
    assert!(store.take_finished_compaction().is_some());
    assert!(!store.blobs().contains(&blob), "the blob stays for ever");
    assert!(store.cache().removed_books().unwrap().is_empty());
    assert_eq!(titles(&store), ["Kept", "New"]);
}

/// The log folder goes away while the library is open (a disk that left): a rebuild fails,
/// and does not make an empty cache from no log.
#[test]
fn a_rebuild_without_the_log_folder_keeps_the_books() {
    let d = dirs();
    let mut store = open(&d);
    store.append(vec![added(BookId(1), "Dune")]).unwrap();
    // Windows does not rename a folder that holds an open file: close the segment.
    store.writer.rotate();
    let (log, away) = (d.data.join("log"), d.data.join("away"));
    fs::rename(&log, &away).unwrap();
    assert!(store.rebuild_cache().is_err());
    assert_eq!(titles(&store), ["Dune"]);
    fs::rename(&away, &log).unwrap();
    store.rebuild_cache().unwrap();
    assert_eq!(titles(&store), ["Dune"]);
}

/// A new book stays in the log, and the cache did not take it. The next new book gets the ID
/// after it.
#[test]
fn a_new_book_takes_no_id_of_a_book_that_only_the_log_holds() {
    let d = dirs();
    let mut store = open(&d);
    store.append(vec![added(BookId(1), "Dune")]).unwrap();

    refuse_records(&d);
    store.writer.fail_next_undo();
    let error = store.append(vec![added(BookId(2), "Emma")]).unwrap_err();
    assert!(error.to_string().contains("may have been saved"), "{error}");

    take_records(&d);
    let book = store.next_book_id().unwrap();
    store.append(vec![added(book, "Frankenstein")]).unwrap();
    assert_eq!(titles(&store), ["Dune", "Emma", "Frankenstein"]);
}
