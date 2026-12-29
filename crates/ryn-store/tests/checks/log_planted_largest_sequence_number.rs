use std::fs;
use std::path::Path;

use ryn_api::{BookId, Timestamp};
use ryn_store::StepClock;
use ryn_store::{Store, StoreError, log};

use crate::test_library::added;

fn open(data_dir: &Path, cache: &Path, now: i64) -> Result<Store, StoreError> {
    Store::open(data_dir, cache, StepClock::at(now, 0), "owner-1")
}

#[test]
fn sec_a_high_number_in_an_older_segment_does_not_make_the_cache_skip_changes() {
    let dir = tempfile::tempdir().unwrap();
    let library = dir.path().join("library");
    let log_dir = library.join("log");
    fs::create_dir_all(&log_dir).unwrap();
    fs::write(
        log_dir.join("000001.jsonl"),
        log::encode_line(1000, Timestamp(1), "owner-1", &added(9, "Planted")),
    )
    .unwrap();
    fs::write(
        log_dir.join("000002.jsonl"),
        log::encode_line(1, Timestamp(2), "owner-1", &added(1, "Real")),
    )
    .unwrap();

    let mut store = open(&library, &dir.path().join("cache/index.db"), 3_000).unwrap();
    let records = store.append(vec![added(3, "Middlemarch")]).unwrap();
    assert!(
        records[0].seq > 1000,
        "the change got seq {}, which is not above the planted seq 1000: the cache skips it",
        records[0].seq
    );
    assert!(
        store.cache().book_exists(BookId(3)).unwrap(),
        "the change did not reach the cache"
    );
}

#[test]
fn sec_a_restored_log_under_a_newer_cache_opens_and_keeps_the_next_change() {
    let dir = tempfile::tempdir().unwrap();
    let cache = dir.path().join("cache/index.db");
    let library = dir.path().join("library");
    let restored = dir.path().join("restored");
    open(&library, &cache, 1_000)
        .unwrap()
        .append(vec![added(1, "Dune")])
        .unwrap();
    let backup = restored.join("log");
    fs::create_dir_all(&backup).unwrap();
    for entry in fs::read_dir(library.join("log")).unwrap() {
        let path = entry.unwrap().path();
        fs::copy(&path, backup.join(path.file_name().unwrap())).unwrap();
    }
    open(&library, &cache, 2_000)
        .unwrap()
        .append(vec![added(2, "Emma")])
        .unwrap();

    let mut store = open(&restored, &cache, 3_000).expect("a restored library opens");
    assert!(
        !store.cache().book_exists(BookId(2)).unwrap(),
        "the cache shows a book that the restored log does not hold"
    );
    store.append(vec![added(3, "Middlemarch")]).unwrap();
    assert!(store.cache().book_exists(BookId(1)).unwrap());
    assert!(
        store.cache().book_exists(BookId(3)).unwrap(),
        "the cache skipped the first change after the restore: its number was applied before"
    );
    drop(store);
    let store = open(&restored, &cache, 4_000).unwrap();
    assert!(store.cache().book_exists(BookId(3)).unwrap());
    assert!(!store.cache().book_exists(BookId(2)).unwrap());
}
