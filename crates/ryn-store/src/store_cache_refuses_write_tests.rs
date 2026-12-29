use std::collections::BTreeMap;

use ryn_api::fault::Fault;

use super::*;
use crate::test_library::{Dirs, added, clock, dirs, open, titles};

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
    let cache = rebuilt.path().join("index.db");
    let other = Store::open(&d.data, &cache, clock(), "owner-1").unwrap();
    assert_eq!(titles(store), titles(&other));
}

#[test]
fn a_cache_that_another_connection_locks_fails_the_append_before_the_log() {
    let d = dirs();
    let mut store = open(&d);
    store.append(vec![added(1, "Dune")]).unwrap();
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

    let version = store.version();
    store.fail_next_cache_apply();
    let error = store.append(vec![added(2, "Emma")]).unwrap_err();
    assert_eq!(store.version(), version, "the cache did not change");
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
