//! The record `taller_cover_not_found` in the cache: a search for a taller cover that
//! found none settles the Small cover finding of that cover (`docs/storage.md`, "Library
//! health").

use std::sync::Arc;

use ryn_api::{BookId, CoverOrigin, Timestamp};
use ryn_store::{BlobRef, Event, HealthRow, Store, SystemClock};

const BOOK: BookId = BookId(1);

fn library() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(
        &dir.path().join("data"),
        &dir.path().join("cache/index.db"),
        Arc::new(SystemClock),
        "owner-1",
    )
    .unwrap();
    store
        .append(vec![Event::BookAdded {
            book: BOOK,
            title: "Middlemarch".into(),
            authors: vec!["George Eliot".into()],
            added_at: Timestamp(500),
        }])
        .unwrap();
    (dir, store)
}

fn set(store: &mut Store, bytes: &[u8], origin: Option<CoverOrigin>) -> BlobRef {
    let blob = store.put_blob_bytes(bytes, "jpg").unwrap();
    store
        .append(vec![Event::CoverSet {
            book: BOOK,
            cover: Some(blob.clone()),
            origin,
        }])
        .unwrap();
    blob
}

fn settle(store: &mut Store, cover: &BlobRef) {
    store
        .append(vec![Event::TallerCoverNotFound {
            book: BOOK,
            cover: cover.clone(),
            sources: vec!["openlibrary".into(), "google".into()],
        }])
        .unwrap();
}

fn row(store: &Store) -> HealthRow {
    store
        .cache()
        .health_rows()
        .unwrap()
        .into_iter()
        .find(|r| r.id == BOOK)
        .unwrap()
}

#[test]
fn the_record_settles_the_current_cover_and_a_new_cover_is_not_settled() {
    let (_dir, mut store) = library();
    let first = set(&mut store, b"first", Some(CoverOrigin::BookFile));
    assert!(!row(&store).cover_settled);

    settle(&mut store, &first);
    assert!(row(&store).cover_settled);

    // Another cover: the check applies again.
    set(
        &mut store,
        b"second",
        Some(CoverOrigin::Fetched("google".into())),
    );
    assert!(!row(&store).cover_settled);
    // A record of the old cover settles nothing.
    settle(&mut store, &first);
    assert!(!row(&store).cover_settled);
}

#[test]
fn the_settled_cover_survives_a_rebuild_of_the_cache() {
    let (_dir, mut store) = library();
    let cover = set(&mut store, b"first", None);
    settle(&mut store, &cover);

    store.rebuild_cache().unwrap();

    assert!(row(&store).cover_settled);
}

#[test]
fn a_health_row_says_if_the_user_chose_the_cover() {
    let (_dir, mut store) = library();
    set(&mut store, b"first", None);
    assert!(!row(&store).cover_chosen);
    set(&mut store, b"second", Some(CoverOrigin::Chosen));
    assert!(row(&store).cover_chosen);
    set(&mut store, b"third", Some(CoverOrigin::BookFile));
    assert!(!row(&store).cover_chosen);
}

#[test]
fn the_record_belongs_to_its_book_and_keeps_no_blob() {
    let cover: BlobRef = format!("{}.jpg", "a".repeat(64)).parse().unwrap();
    let event = Event::TallerCoverNotFound {
        book: BOOK,
        cover,
        sources: vec!["openlibrary".into()],
    };
    // Compaction deletes it with a removed book; it keeps no old cover alive.
    assert_eq!(event.book(), Some(BOOK));
    assert!(event.blobs().is_empty());
}

#[test]
fn compaction_deletes_the_record_with_a_removed_book() {
    let (dir, mut store) = library();
    let cover = set(&mut store, b"first", None);
    settle(&mut store, &cover);
    store
        .append(vec![Event::BookRemoved { book: BOOK }])
        .unwrap();

    store.compact().unwrap();

    let log = dir.path().join("data/log");
    let text: String = std::fs::read_dir(&log)
        .unwrap()
        .map(|e| std::fs::read_to_string(e.unwrap().path()).unwrap())
        .collect();
    assert!(text.contains("book_removed"), "{text}");
    assert!(!text.contains("taller_cover_not_found"), "{text}");
}
