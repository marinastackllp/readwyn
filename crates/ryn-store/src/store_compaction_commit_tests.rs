use super::*;
use crate::StepClock;

#[test]
fn an_open_finishes_a_compaction_after_its_commit_point() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let log = data.join("log");
    fs::create_dir_all(&log).unwrap();
    fs::write(log.join("000001.jsonl"), b"").unwrap();
    fs::write(log.join(".tmp-99999999-0"), b"").unwrap();
    let commit = Commit {
        at: Timestamp(42_000),
        renames: vec![(".tmp-99999999-0".into(), "000001.jsonl".into())],
        blobs: Vec::new(),
    };
    fs::write(log.join(COMMIT_FILE), serde_json::to_vec(&commit).unwrap()).unwrap();
    let mut store = Store::open(
        &data,
        &dir.path().join("cache/index.db"),
        StepClock::at(1_000_000, 1000),
        "owner-1",
    )
    .unwrap();
    assert_eq!(store.take_finished_compaction(), Some(Timestamp(42_000)));
    assert_eq!(store.take_finished_compaction(), None);
    assert!(log.join(COMMIT_FILE).exists());
    store.end_compaction().unwrap();
    assert!(!log.join(COMMIT_FILE).exists());
    assert!(!log.join(".tmp-99999999-0").exists());
    assert!(log.join("000001.jsonl").exists());
}

#[cfg(unix)]
#[test]
fn an_open_removes_the_files_of_a_compaction_before_its_commit_point() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let log = data.join("log");
    fs::create_dir_all(&log).unwrap();
    fs::write(log.join(".tmp-99999999-0"), b"half").unwrap();
    let mut store = Store::open(
        &data,
        &dir.path().join("cache/index.db"),
        StepClock::at(1_000_000, 1000),
        "owner-1",
    )
    .unwrap();
    assert_eq!(store.take_finished_compaction(), None);
    assert!(!log.join(".tmp-99999999-0").exists());
}

#[test]
fn an_open_without_its_log_keeps_the_cache() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let cache = dir.path().join("cache/index.db");
    let clock = || -> Arc<dyn Clock> { StepClock::at(1_000_000, 1000) };
    {
        let mut store = Store::open(&data, &cache, clock(), "owner-1").unwrap();
        store
            .append(vec![crate::Event::BookAdded {
                book: BookId(1),
                title: "Dune".into(),
                authors: vec!["Frank Herbert".into()],
                added_at: Timestamp(5),
            }])
            .unwrap();
    }
    let away = dir.path().join("away");
    fs::rename(&data, &away).unwrap();
    assert!(Store::open(&data, &cache, clock(), "owner-1").is_err());
    fs::remove_dir_all(&data).unwrap();
    fs::rename(&away, &data).unwrap();
    let store = Store::open(&data, &cache, clock(), "owner-1").unwrap();
    assert_eq!(store.cache().applied().unwrap(), 1);
}

#[test]
fn a_compaction_that_fails_after_its_commit_point_ends_at_the_next_open() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let cache = dir.path().join("cache/index.db");
    let clock = || -> Arc<dyn Clock> { StepClock::at(1_000_000, 1000) };
    let mut store = Store::open(&data, &cache, clock(), "owner-1").unwrap();
    store
        .append(vec![
            Event::BookAdded {
                book: BookId(1),
                title: "Gone".into(),
                authors: vec!["Nobody".into()],
                added_at: Timestamp(10),
            },
            Event::BookAdded {
                book: BookId(2),
                title: "Kept".into(),
                authors: vec!["Somebody".into()],
                added_at: Timestamp(20),
            },
            Event::BookRemoved { book: BookId(1) },
        ])
        .unwrap();
    store.fail_next_cache_rebuild();
    assert!(store.compact().is_err());
    assert!(data.join("log").join(COMMIT_FILE).exists());
    drop(store);
    let mut store = Store::open(&data, &cache, clock(), "owner-1").unwrap();
    assert!(store.take_finished_compaction().is_some());
    store.end_compaction().unwrap();
    assert!(!data.join("log").join(COMMIT_FILE).exists());
    assert!(store.cache().removed_books().unwrap().is_empty());
}

#[test]
fn a_compaction_whose_time_is_not_recorded_gives_it_at_the_next_open() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let cache = dir.path().join("cache/index.db");
    let clock = || -> Arc<dyn Clock> { StepClock::at(1_000_000, 1000) };
    let mut store = Store::open(&data, &cache, clock(), "owner-1").unwrap();
    store
        .append(vec![
            Event::BookAdded {
                book: BookId(1),
                title: "Gone".into(),
                authors: vec!["Nobody".into()],
                added_at: Timestamp(10),
            },
            Event::BookAdded {
                book: BookId(2),
                title: "Kept".into(),
                authors: vec!["Somebody".into()],
                added_at: Timestamp(20),
            },
            Event::BookRemoved { book: BookId(1) },
        ])
        .unwrap();
    assert_eq!(store.compact().unwrap().books_purged, 1);
    drop(store);
    let mut store = Store::open(&data, &cache, clock(), "owner-1").unwrap();
    assert!(store.take_finished_compaction().is_some());
    assert!(store.cache().removed_books().unwrap().is_empty());
    store.end_compaction().unwrap();
    drop(store);
    let mut store = Store::open(&data, &cache, clock(), "owner-1").unwrap();
    assert_eq!(store.take_finished_compaction(), None);
}

fn book_with_file(book: u64, blob: &BlobRef) -> Vec<Event> {
    vec![
        Event::BookAdded {
            book: BookId(book),
            title: format!("Book {book}"),
            authors: vec!["Somebody".into()],
            added_at: Timestamp(10),
        },
        Event::FormatAdded {
            book: BookId(book),
            format: ryn_api::Format::Epub,
            blob: blob.clone(),
            size: 4,
            original_name: None,
        },
    ]
}

#[test]
fn a_compaction_that_ends_again_keeps_a_blob_that_a_book_that_stays_names() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let cache = dir.path().join("cache/index.db");
    let clock = || -> Arc<dyn Clock> { StepClock::at(1_000_000, 1000) };
    let mut store = Store::open(&data, &cache, clock(), "owner-1").unwrap();
    let blob = store.put_blob_bytes(b"epub", "epub").unwrap();
    store.append(book_with_file(1, &blob)).unwrap();
    store.append(book_with_file(2, &blob)).unwrap();
    store
        .append(vec![Event::BookRemoved { book: BookId(1) }])
        .unwrap();
    store
        .append(vec![Event::BookRemoved { book: BookId(2) }])
        .unwrap();
    assert_eq!(store.compact().unwrap().blobs_deleted, 1);
    assert!(data.join("log").join(COMMIT_FILE).exists());
    let again = store.put_blob_bytes(b"epub", "epub").unwrap();
    assert_eq!(again, blob);
    store.append(book_with_file(3, &blob)).unwrap();
    drop(store);

    let mut store = Store::open(&data, &cache, clock(), "owner-1").unwrap();
    assert!(store.take_finished_compaction().is_some());
    assert!(
        store.blobs().contains(&blob),
        "the open deleted the file of book 3, which stays"
    );
}

#[test]
fn compaction_keeps_a_blob_that_a_record_of_a_newer_build_names() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let cache = dir.path().join("cache/index.db");
    let clock = || -> Arc<dyn Clock> { StepClock::at(1_000_000, 1000) };
    let mut store = Store::open(&data, &cache, clock(), "owner-1").unwrap();
    let blob = store.put_blob_bytes(b"epub", "epub").unwrap();
    store.append(book_with_file(1, &blob)).unwrap();
    store
        .append(vec![Event::BookAdded {
            book: BookId(2),
            title: "Kept".into(),
            authors: vec!["Somebody".into()],
            added_at: Timestamp(10),
        }])
        .unwrap();
    store
        .append(vec![Event::BookRemoved { book: BookId(1) }])
        .unwrap();
    drop(store);
    let rec = format!(
        r#"{{"seq":5,"ts":1,"v":1,"by":"owner-1","event":{{"type":"edition_added","book":2,"file":"{blob}"}}}}"#
    );
    fs::write(
        data.join("log").join("000002.jsonl"),
        format!(
            "{{\"rec\":{rec},\"sum\":\"{:08x}\"}}\n",
            crc32fast::hash(rec.as_bytes())
        ),
    )
    .unwrap();

    let mut store = Store::open(&data, &cache, clock(), "owner-1").unwrap();
    assert_eq!(store.compact().unwrap().blobs_deleted, 0);
    assert!(store.blobs().contains(&blob));
}
