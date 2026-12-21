//! An append is all or nothing also when the cache does not take it (`docs/storage.md`,
//! "Write order"): a cache that another connection locks fails the step before the log
//! changes, and records that the cache did not take leave the log again.

use std::collections::BTreeMap;
use std::time::Duration;

use ryn_api::fault::Fault;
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

fn open_at(d: &Dirs, cache: &Path) -> Store {
    Store::open(&d.data, cache, StepClock::at(1_000_000, 1000), "owner-1").unwrap()
}

fn open(d: &Dirs) -> Store {
    open_at(d, &d.cache)
}

fn added(book: u64, title: &str) -> Event {
    Event::BookAdded {
        book: BookId(book),
        title: title.into(),
        authors: vec!["Somebody".into()],
        added_at: Timestamp(book as i64),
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

/// The bytes of each file of the log.
fn log_files(d: &Dirs) -> BTreeMap<PathBuf, Vec<u8>> {
    fs::read_dir(d.data.join("log"))
        .unwrap()
        .map(|entry| {
            let path = entry.unwrap().path();
            let bytes = fs::read(&path).unwrap();
            (path, bytes)
        })
        .collect()
}

/// The cache of `store` equals a cache that a rebuild from the log gives.
fn assert_cache_equals_rebuild(d: &Dirs, store: &Store) {
    let rebuilt = tempfile::tempdir().unwrap();
    let other = open_at(d, &rebuilt.path().join("index.db"));
    assert_eq!(titles(store), titles(&other));
}

/// Another program holds the write lock of the cache (a second connection in `BEGIN
/// EXCLUSIVE`). The append fails with the fault of a file in use, and the log is as before.
/// When the lock goes, the next append takes the same sequence number.
#[test]
fn a_cache_that_another_connection_locks_fails_the_append_before_the_log() {
    let d = dirs();
    let mut store = open(&d);
    store.append(vec![added(1, "Dune")]).unwrap();
    store.cache.wait_for_locks(Duration::from_millis(50));
    let before = log_files(&d);
    let version = store.version();

    let other = rusqlite::Connection::open(&d.cache).unwrap();
    other.execute_batch("BEGIN EXCLUSIVE").unwrap();
    let error = store.append(vec![added(2, "Emma")]).unwrap_err();
    assert_eq!(error.fault(), Some(Fault::FileInUse), "{error}");
    assert_eq!(log_files(&d), before, "the log is as before");
    assert_eq!(titles(&store), ["Dune"]);
    assert_eq!(store.version(), version, "the cache did not change");

    other.execute_batch("COMMIT").unwrap();
    drop(other);
    let records = store.append(vec![added(3, "Frankenstein")]).unwrap();
    assert_eq!(records[0].seq, 2, "the failed append used no number");
    assert_eq!(titles(&store), ["Dune", "Frankenstein"]);
    assert_cache_equals_rebuild(&d, &store);
    drop(store);
    let store = open(&d);
    assert_eq!(titles(&store), ["Dune", "Frankenstein"]);
}

/// The apply of the cache fails after the records reached the log. The records leave the
/// log again: the step that says that it failed changes nothing.
#[test]
fn a_failed_cache_apply_takes_its_records_out_of_the_log() {
    let d = dirs();
    let mut store = open(&d);
    store.append(vec![added(1, "Dune")]).unwrap();
    let before = log_files(&d);

    store.fail_next_cache_apply();
    let error = store.append(vec![added(2, "Emma")]).unwrap_err();
    assert!(
        !error.to_string().contains("may have been saved"),
        "{error}"
    );
    assert_eq!(log_files(&d), before, "the log is as before");
    assert_eq!(titles(&store), ["Dune"]);

    let records = store.append(vec![added(3, "Frankenstein")]).unwrap();
    assert_eq!(
        records[0].seq, 2,
        "the removed records gave back their number"
    );
    assert_eq!(titles(&store), ["Dune", "Frankenstein"]);
    assert_cache_equals_rebuild(&d, &store);
    drop(store);
    let store = open(&d);
    assert_eq!(titles(&store), ["Dune", "Frankenstein"]);
}

/// The apply of the cache fails, and the records cannot leave the log. They count: the error
/// says that the change may have been saved, and the cache reads them from the log at once.
#[test]
fn records_that_the_cache_did_not_take_and_that_stay_in_the_log_reach_the_cache() {
    let d = dirs();
    let mut store = open(&d);
    store.append(vec![added(1, "Dune")]).unwrap();

    store.fail_next_cache_apply();
    store.writer.fail_next_undo();
    let error = store.append(vec![added(2, "Emma")]).unwrap_err();
    assert!(error.to_string().contains("may have been saved"), "{error}");
    assert_eq!(titles(&store), ["Dune", "Emma"]);
    assert_cache_equals_rebuild(&d, &store);

    let records = store.append(vec![added(3, "Frankenstein")]).unwrap();
    assert_eq!(
        records[0].seq, 3,
        "the records that stay keep their numbers"
    );
    assert_eq!(titles(&store), ["Dune", "Emma", "Frankenstein"]);
    drop(store);
    let store = open(&d);
    assert_eq!(titles(&store), ["Dune", "Emma", "Frankenstein"]);
    assert_cache_equals_rebuild(&d, &store);
}

/// A compaction gives the time of its commit. If the caller cannot record it, the next open
/// gives the same time: the time of the compaction does not depend on the moment of its
/// record (`docs/storage.md`, "Compaction").
#[test]
fn a_compaction_gives_the_time_of_its_commit_now_and_at_the_next_open() {
    let d = dirs();
    let mut store = open(&d);
    store
        .append(vec![
            added(1, "Gone"),
            added(2, "Kept"),
            Event::BookRemoved { book: BookId(1) },
        ])
        .unwrap();
    assert_eq!(store.compact().unwrap().books_purged, 1);
    let at = store.take_finished_compaction();
    assert!(at.is_some());
    assert_eq!(store.take_finished_compaction(), None);
    // The caller did not record the time: no `end_compaction`.
    drop(store);
    let mut store = open(&d);
    assert_eq!(store.take_finished_compaction(), at);
}
