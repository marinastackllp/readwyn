//! Settings › Libraries says how much "Compact" frees (`LibraryStats::reclaimable_bytes`,
//! from `Cache::blobs_of_removed_books`). The figure counts each blob that compaction
//! deletes, also an earlier cover of a removed book (`docs/storage.md`, "Deletion").

use std::sync::Arc;

use ryn_api::{BookId, CoverOrigin, Format, Timestamp};
use ryn_store::{BlobRef, Event, Store, SystemClock};

const BOOK: BookId = BookId(1);

fn size_of(store: &Store, blob: &BlobRef) -> u64 {
    std::fs::metadata(store.blobs().path(blob))
        .map(|m| m.len())
        .unwrap_or(0)
}

#[test]
fn the_size_to_free_is_the_size_that_compaction_frees() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(
        &dir.path().join("data"),
        &dir.path().join("cache/index.db"),
        Arc::new(SystemClock),
        "owner-1",
    )
    .unwrap();

    // A book with its file and the cover of the book file.
    let file = store.put_blob_bytes(&[b'e'; 4_000], "epub").unwrap();
    let file_cover = store.put_blob_bytes(&[1u8; 30_000], "jpg").unwrap();
    store
        .append(vec![
            Event::BookAdded {
                book: BOOK,
                title: "Middlemarch".into(),
                authors: vec!["George Eliot".into()],
                added_at: Timestamp(500),
            },
            Event::FormatAdded {
                book: BOOK,
                format: Format::Epub,
                blob: file.clone(),
                size: 4_000,
                original_name: Some("middlemarch.epub".into()),
            },
            Event::CoverSet {
                book: BOOK,
                cover: Some(file_cover.clone()),
                origin: Some(CoverOrigin::BookFile),
            },
        ])
        .unwrap();
    // The reader chooses another cover in Edit details, then removes the book.
    let chosen_cover = store.put_blob_bytes(&[2u8; 50_000], "jpg").unwrap();
    store
        .append(vec![Event::CoverSet {
            book: BOOK,
            cover: Some(chosen_cover.clone()),
            origin: Some(CoverOrigin::Chosen),
        }])
        .unwrap();
    store
        .append(vec![Event::BookRemoved { book: BOOK }])
        .unwrap();

    // What Settings › Libraries shows as "… to free".
    let shown: u64 = store
        .cache()
        .blobs_of_removed_books()
        .unwrap()
        .iter()
        .map(|blob| size_of(&store, blob))
        .sum();

    // What "Compact" frees.
    let blobs = [file, file_cover, chosen_cover];
    let sizes: Vec<u64> = blobs.iter().map(|blob| size_of(&store, blob)).collect();
    store.compact().unwrap();
    let freed: u64 = blobs
        .iter()
        .zip(&sizes)
        .filter(|(blob, _)| !store.blobs().contains(blob))
        .map(|(_, size)| *size)
        .sum();

    assert_eq!(
        shown, freed,
        "the size \"to free\" ({shown} bytes) is not the size that compaction frees \
         ({freed} bytes): the figure leaves out the earlier cover of the removed book, \
         which compaction deletes"
    );
}

/// The other way round: a book that stays had a cover that a removed book still uses.
/// Compaction keeps that cover, because a record of the book that stays names it, so the
/// figure does not count it.
#[test]
fn the_size_to_free_leaves_out_an_earlier_cover_of_a_book_that_stays() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(
        &dir.path().join("data"),
        &dir.path().join("cache/index.db"),
        Arc::new(SystemClock),
        "owner-1",
    )
    .unwrap();
    const COPY: BookId = BookId(2);
    let shared = store.put_blob_bytes(&[3u8; 30_000], "jpg").unwrap();
    let later = store.put_blob_bytes(&[4u8; 20_000], "jpg").unwrap();
    let copy_file = store.put_blob_bytes(&[b'f'; 4_000], "epub").unwrap();
    let mut events = Vec::new();
    for book in [BOOK, COPY] {
        events.push(Event::BookAdded {
            book,
            title: "Middlemarch".into(),
            authors: vec!["George Eliot".into()],
            added_at: Timestamp(500),
        });
        events.push(Event::CoverSet {
            book,
            cover: Some(shared.clone()),
            origin: Some(CoverOrigin::BookFile),
        });
    }
    events.push(Event::FormatAdded {
        book: COPY,
        format: Format::Epub,
        blob: copy_file.clone(),
        size: 4_000,
        original_name: Some("middlemarch.epub".into()),
    });
    store.append(events).unwrap();
    // The book that stays takes another cover; then the copy goes.
    store
        .append(vec![Event::CoverSet {
            book: BOOK,
            cover: Some(later.clone()),
            origin: Some(CoverOrigin::Chosen),
        }])
        .unwrap();
    store
        .append(vec![Event::BookRemoved { book: COPY }])
        .unwrap();

    let shown = store.cache().blobs_of_removed_books().unwrap();
    assert_eq!(shown, vec![copy_file.clone()], "only the file of the copy");
    store.compact().unwrap();
    assert!(
        store.blobs().contains(&shared),
        "compaction keeps the cover"
    );
    assert!(
        !store.blobs().contains(&copy_file),
        "compaction frees the file"
    );
}
