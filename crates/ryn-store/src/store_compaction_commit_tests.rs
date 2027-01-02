use ryn_api::fs_retry::test_holds::hold;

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
    let at = store.take_finished_compaction();
    assert!(at.is_some());
    assert_eq!(store.take_finished_compaction(), None);
    drop(store);
    let mut store = Store::open(&data, &cache, clock(), "owner-1").unwrap();
    assert_eq!(store.take_finished_compaction(), at);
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
fn a_compaction_after_one_whose_rename_failed_deletes_the_files_of_both() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let cache = dir.path().join("cache/index.db");
    let mut store = Store::open(&data, &cache, StepClock::at(1_000_000, 1000), "owner-1").unwrap();
    let blob = store.put_blob_bytes(b"epub", "epub").unwrap();
    let kept = store.put_blob_bytes(b"kept", "epub").unwrap();
    store.append(book_with_file(1, &blob)).unwrap();
    store.writer.rotate();
    store
        .append(vec![Event::BookRemoved { book: BookId(1) }])
        .unwrap();
    store.append(book_with_file(2, &kept)).unwrap();
    let second = data.join("log/000002.jsonl");
    let bytes = fs::read(&second).unwrap();

    let failed = store.compact_with(&mut |percent| {
        if percent == 90 {
            fs::remove_file(&second).unwrap();
            fs::create_dir(&second).unwrap();
        }
        true
    });
    assert!(failed.is_err());
    fs::remove_dir(&second).unwrap();
    fs::write(&second, bytes).unwrap();
    store.compact().unwrap();
    store.end_compaction().unwrap();

    assert!(!data.join("log").join(COMMIT_FILE).exists());
    assert!(
        !store.blobs().contains(&blob),
        "the file of the removed book stays, and no list names it"
    );
    assert!(store.blobs().contains(&kept));
    assert!(store.cache().removed_books().unwrap().is_empty());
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

#[track_caller]
fn assert_open_refuses(dir: &Path, renames: &[(&str, &str)]) {
    let error = error_of_open(dir, renames);
    assert!(
        matches!(error, StoreError::Invalid(_)),
        "{renames:?}: {error}"
    );
}

#[track_caller]
fn error_of_open(dir: &Path, renames: &[(&str, &str)]) -> StoreError {
    let data = dir.join("data");
    let log = data.join("log");
    fs::create_dir_all(&log).unwrap();
    fs::write(dir.join("mine.txt"), b"mine").unwrap();
    fs::write(dir.join("other.txt"), b"other").unwrap();
    let commit = serde_json::json!({ "at": 0, "renames": renames, "blobs": [] });
    fs::write(log.join(COMMIT_FILE), commit.to_string()).unwrap();
    let opened = Store::open(
        &data,
        &dir.join("cache/index.db"),
        StepClock::at(1_000_000, 1000),
        "owner-1",
    );
    let read = |name: &str| fs::read_to_string(dir.join(name)).unwrap_or_default();
    assert_eq!(
        (read("mine.txt"), read("other.txt")),
        ("mine".into(), "other".into()),
        "{renames:?} changed a file outside the library"
    );
    opened.err().expect("the open refuses the renames")
}

#[test]
fn sec_an_open_moves_no_file_from_outside_the_log() {
    let dir = tempfile::tempdir().unwrap();
    let absolute = |name: &str| dir.path().join(name).to_str().unwrap().to_owned();
    for (from, to) in [
        ("../../mine.txt".to_owned(), "../../other.txt".to_owned()),
        (absolute("mine.txt"), absolute("other.txt")),
        ("../../mine.txt".to_owned(), "000001.jsonl".to_owned()),
        (
            ".tmp-1-0/../../../mine.txt".to_owned(),
            "000001.jsonl".to_owned(),
        ),
    ] {
        assert_open_refuses(dir.path(), &[(&from, &to)]);
    }
}

#[test]
fn sec_an_open_writes_no_file_outside_the_log() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("data/log");
    fs::create_dir_all(&log).unwrap();
    let absolute = dir.path().join("other.txt").to_str().unwrap().to_owned();
    for to in [
        "../../other.txt",
        "../../other.jsonl",
        &absolute,
        "compaction.txt",
        "",
        "..",
    ] {
        fs::write(log.join(".tmp-99999999-0"), b"planted").unwrap();
        fs::write(log.join(".tmp-99999999-1"), b"planted").unwrap();
        assert_open_refuses(
            dir.path(),
            &[(".tmp-99999999-0", "000001.jsonl"), (".tmp-99999999-1", to)],
        );
        assert!(!dir.path().join("other.jsonl").exists());
        assert!(
            !log.join("000001.jsonl").exists(),
            "a refused commit changed a segment"
        );
    }
}

#[cfg(unix)]
#[test]
fn sec_an_open_puts_no_link_in_the_place_of_a_segment() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("data/log");
    fs::create_dir_all(&log).unwrap();
    fs::write(log.join("000001.jsonl"), b"").unwrap();
    std::os::unix::fs::symlink(dir.path().join("mine.txt"), log.join(".tmp-99999999-0")).unwrap();
    let error = error_of_open(dir.path(), &[(".tmp-99999999-0", "000001.jsonl")]);
    assert!(matches!(error, StoreError::Io { .. }), "{error}");
    assert!(!crate::blob::is_not_regular(&log.join("000001.jsonl")));
}

#[cfg(unix)]
#[test]
fn sec_an_open_changes_no_log_through_a_link() {
    let dir = tempfile::tempdir().unwrap();
    let other = dir.path().join("other-log");
    let data = dir.path().join("data");
    fs::create_dir_all(&other).unwrap();
    fs::create_dir_all(&data).unwrap();
    fs::write(other.join("000001.jsonl"), b"").unwrap();
    fs::write(other.join(".tmp-99999999-0"), b"rewritten").unwrap();
    fs::write(
        other.join(COMMIT_FILE),
        br#"{"at":0,"renames":[[".tmp-99999999-0","000001.jsonl"]],"blobs":[]}"#,
    )
    .unwrap();
    std::os::unix::fs::symlink(&other, data.join("log")).unwrap();
    let opened = Store::open(
        &data,
        &dir.path().join("cache/index.db"),
        StepClock::at(1_000_000, 1000),
        "owner-1",
    );
    assert!(matches!(opened, Err(StoreError::Io { .. })));
    assert_eq!(fs::read(other.join("000001.jsonl")).unwrap(), b"");
    assert_eq!(
        fs::read(other.join(".tmp-99999999-0")).unwrap(),
        b"rewritten"
    );
}

#[cfg(unix)]
#[test]
fn an_open_finishes_a_compaction_of_a_segment_with_the_name_of_a_sync_tool() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("data/log");
    fs::create_dir_all(&log).unwrap();
    let name = r"000001 (Anna\'s Mac, 10:42).jsonl";
    fs::write(log.join(name), b"").unwrap();
    let kept = log::encode_line(
        1,
        Timestamp(5),
        "owner-1",
        &book_with_file(
            1,
            &BlobRef {
                hash: "0".repeat(64),
                extension: "epub".into(),
            },
        )[0],
    );
    fs::write(log.join(".tmp-99999999-0"), kept).unwrap();
    let commit = serde_json::json!({
        "at": 0, "renames": [[".tmp-99999999-0", name]], "blobs": []
    });
    fs::write(log.join(COMMIT_FILE), commit.to_string()).unwrap();
    let store = Store::open(
        &dir.path().join("data"),
        &dir.path().join("cache/index.db"),
        StepClock::at(1_000_000, 1000),
        "owner-1",
    )
    .unwrap();
    assert_eq!(store.cache().applied().unwrap(), 1);
}

#[test]
fn a_compaction_waits_for_another_program_that_holds_a_segment() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let log = data.join("log");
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
    let segment = store.current_segment().to_owned();
    let held = hold(&segment, 2);
    assert_eq!(store.compact().unwrap().segments_rewritten, 1);
    assert!(held.has_ended());
    let held = hold(&log.join(COMMIT_FILE), 2);
    store.end_compaction().unwrap();
    assert!(held.has_ended());
    assert!(!log.join(COMMIT_FILE).exists());
    drop(store);

    fs::copy(&segment, log.join(".tmp-99999999-0")).unwrap();
    let commit = Commit {
        at: Timestamp(42_000),
        renames: vec![(".tmp-99999999-0".into(), file_name(&segment))],
        blobs: Vec::new(),
    };
    fs::write(log.join(COMMIT_FILE), serde_json::to_vec(&commit).unwrap()).unwrap();
    let held = hold(&segment, 2);
    let mut store = Store::open(&data, &cache, clock(), "owner-1").unwrap();
    assert!(held.has_ended());
    assert_eq!(store.take_finished_compaction(), Some(Timestamp(42_000)));
}

#[test]
fn a_library_opens_while_another_program_holds_the_file_of_a_removed_book() {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    let cache = dir.path().join("cache/index.db");
    let clock = || -> Arc<dyn Clock> { StepClock::at(1_000_000, 1000) };
    let mut store = Store::open(&data, &cache, clock(), "owner-1").unwrap();
    let gone = store.put_blob_bytes(b"gone", "epub").unwrap();
    let kept = store.put_blob_bytes(b"kept", "epub").unwrap();
    store.append(book_with_file(1, &gone)).unwrap();
    store.append(book_with_file(2, &kept)).unwrap();
    store
        .append(vec![Event::BookRemoved { book: BookId(1) }])
        .unwrap();
    let held = hold(&store.blobs().path(&gone), u32::MAX);
    assert!(store.compact().is_err());
    drop(store);

    let mut store = Store::open(&data, &cache, clock(), "owner-1").unwrap();
    assert!(
        store
            .cache()
            .book(BookId(1), store.blobs())
            .unwrap()
            .is_none()
    );
    assert!(
        store
            .cache()
            .book(BookId(2), store.blobs())
            .unwrap()
            .is_some()
    );
    assert!(store.blobs().contains(&kept));
    assert_eq!(
        store.take_finished_compaction(),
        None,
        "the end of the compaction deletes the list with the held file"
    );
    store.append(book_with_file(3, &kept)).unwrap();

    drop(held);
    assert_eq!(store.compact().unwrap().blobs_deleted, 1);
    assert!(store.take_finished_compaction().is_some());
    assert!(!store.blobs().contains(&gone));
    assert!(store.blobs().contains(&kept));
    assert!(
        store
            .cache()
            .book(BookId(3), store.blobs())
            .unwrap()
            .is_some()
    );
}
