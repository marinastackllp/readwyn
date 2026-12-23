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

fn assert_cache_equals_rebuild(d: &Dirs, store: &Store) {
    let rebuilt = tempfile::tempdir().unwrap();
    let other = open_at(d, &rebuilt.path().join("index.db"));
    assert_eq!(titles(store), titles(&other));
}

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
    drop(store);
    let mut store = open(&d);
    assert_eq!(store.take_finished_compaction(), at);
}
