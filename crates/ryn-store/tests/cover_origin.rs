//! The origin of the cover of a book in the cache: chosen by the user, the book file, or
//! fetched (`docs/storage.md`, "Covers").

use std::sync::Arc;

use ryn_api::{BookId, CoverOrigin, Timestamp};
use ryn_store::{Event, Store, SystemClock};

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

fn set(store: &mut Store, bytes: &[u8], origin: Option<CoverOrigin>) {
    let blob = store.put_blob_bytes(bytes, "jpg").unwrap();
    store
        .append(vec![Event::CoverSet {
            book: BOOK,
            cover: Some(blob),
            origin,
        }])
        .unwrap();
}

#[test]
fn the_cache_keeps_the_origin_of_the_last_cover() {
    let (_dir, mut store) = library();
    assert_eq!(store.cache().cover_origin(BOOK).unwrap(), None);

    set(&mut store, b"first", Some(CoverOrigin::BookFile));
    assert_eq!(
        store.cache().cover_origin(BOOK).unwrap(),
        Some(CoverOrigin::BookFile)
    );
    set(
        &mut store,
        b"second",
        Some(CoverOrigin::Fetched("google".into())),
    );
    assert_eq!(
        store.cache().cover_origin(BOOK).unwrap(),
        Some(CoverOrigin::Fetched("google".into()))
    );
    set(&mut store, b"third", Some(CoverOrigin::Chosen));
    assert_eq!(
        store.cache().cover_origin(BOOK).unwrap(),
        Some(CoverOrigin::Chosen)
    );
    // A record without an origin leaves the cover without one.
    set(&mut store, b"fourth", None);
    assert_eq!(store.cache().cover_origin(BOOK).unwrap(), None);
    // No cover has no origin.
    store
        .append(vec![Event::CoverSet {
            book: BOOK,
            cover: None,
            origin: Some(CoverOrigin::Chosen),
        }])
        .unwrap();
    assert_eq!(store.cache().cover_origin(BOOK).unwrap(), None);
}
