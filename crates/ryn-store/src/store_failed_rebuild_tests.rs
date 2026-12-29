use super::*;
use crate::test_library::{Dirs, added, dirs, open, titles};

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

#[test]
fn a_compaction_whose_rebuild_fails_keeps_the_books() {
    let d = dirs();
    let mut store = open(&d);
    store
        .append(vec![
            added(1, "Dune"),
            added(2, "Emma"),
            added(3, "Gone"),
            Event::BookRemoved { book: BookId(3) },
        ])
        .unwrap();

    refuse_records(&d);
    assert!(store.compact().is_err());
    assert_eq!(titles(&store), ["Dune", "Emma"], "after the failed rebuild");

    take_records(&d);
    let book = store.next_book_id().unwrap();
    store.append(vec![added(book.0, "Frankenstein")]).unwrap();
    assert_eq!(titles(&store), ["Dune", "Emma", "Frankenstein"]);
    drop(store);
    assert_eq!(titles(&open(&d)), ["Dune", "Emma", "Frankenstein"]);
}

#[test]
fn a_compaction_after_one_whose_rebuild_failed_deletes_the_blobs() {
    let d = dirs();
    let mut store = open(&d);
    let blob = store.put_blob_bytes(b"epub", "epub").unwrap();
    store
        .append(vec![
            added(1, "Gone"),
            Event::FormatAdded {
                book: BookId(1),
                format: ryn_api::Format::Epub,
                blob: blob.clone(),
                size: 4,
                original_name: None,
            },
            added(2, "Kept"),
            Event::BookRemoved { book: BookId(1) },
        ])
        .unwrap();

    refuse_records(&d);
    assert!(store.compact().is_err());
    take_records(&d);
    store.append(vec![added(3, "New")]).unwrap();
    assert_eq!(store.compact().unwrap().blobs_deleted, 1);
    assert!(store.take_finished_compaction().is_some());
    assert!(!store.blobs().contains(&blob), "the blob stays for ever");
    assert!(store.cache().removed_books().unwrap().is_empty());
    assert_eq!(titles(&store), ["Kept", "New"]);
}

#[test]
fn a_rebuild_without_the_log_folder_keeps_the_books() {
    let d = dirs();
    let mut store = open(&d);
    store.append(vec![added(1, "Dune")]).unwrap();
    // Windows does not rename a folder that holds an open file.
    store.writer.rotate();
    let (log, away) = (d.data.join("log"), d.data.join("away"));
    fs::rename(&log, &away).unwrap();
    assert!(store.rebuild_cache().is_err());
    assert_eq!(titles(&store), ["Dune"]);
    fs::rename(&away, &log).unwrap();
    store.rebuild_cache().unwrap();
    assert_eq!(titles(&store), ["Dune"]);
}

#[test]
fn a_new_book_takes_no_id_of_a_book_that_only_the_log_holds() {
    let d = dirs();
    let mut store = open(&d);
    store.append(vec![added(1, "Dune")]).unwrap();

    refuse_records(&d);
    store.writer.fail_next_undo();
    let error = store.append(vec![added(2, "Emma")]).unwrap_err();
    assert!(error.to_string().contains("may have been saved"), "{error}");

    take_records(&d);
    let book = store.next_book_id().unwrap();
    store.append(vec![added(book.0, "Frankenstein")]).unwrap();
    assert_eq!(titles(&store), ["Dune", "Emma", "Frankenstein"]);
}
