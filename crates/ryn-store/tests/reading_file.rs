//! The reading file of a book with two originals: the reader stays in the file of the
//! original that joined the book first, so a later format never moves the reading place
//! and the highlights to other chapters (`docs/storage.md`, "File groups").

use std::path::Path;

use ryn_api::{BookId, Format, Timestamp};
use ryn_store::StepClock;
use ryn_store::{BlobRef, Event, Store};

fn open(dir: &Path) -> Store {
    Store::open(
        &dir.join("library"),
        &dir.join("cache").join("index.db"),
        StepClock::at(1_700_000_000_000, 1000),
        "owner-1",
    )
    .unwrap()
}

fn added(store: &mut Store) {
    store
        .append(vec![Event::BookAdded {
            book: BookId(1),
            title: "Dune".into(),
            authors: vec!["Frank Herbert".into()],
            added_at: Timestamp(1),
        }])
        .unwrap();
}

/// The publisher's EPUB 3: it needs no conversion.
fn add_epub3(store: &mut Store) -> BlobRef {
    let epub = store
        .put_blob_bytes(b"the publisher's epub 3", "epub")
        .unwrap();
    store
        .append(vec![
            Event::FormatAdded {
                book: BookId(1),
                format: Format::Epub,
                blob: epub.clone(),
                size: 22,
                original_name: None,
            },
            Event::ConversionNotNeeded {
                book: BookId(1),
                source: epub.clone(),
                converter: 1,
            },
        ])
        .unwrap();
    epub
}

/// A MOBI and its converted EPUB 3. Returns the converted EPUB 3.
fn add_mobi(store: &mut Store) -> BlobRef {
    let mobi = store.put_blob_bytes(b"the mobi", "mobi").unwrap();
    let converted = store
        .put_blob_bytes(b"the epub 3 of the mobi", "epub")
        .unwrap();
    store
        .append(vec![Event::FormatAdded {
            book: BookId(1),
            format: Format::Mobi,
            blob: mobi.clone(),
            size: 8,
            original_name: None,
        }])
        .unwrap();
    store
        .append(vec![Event::ConversionAdded {
            book: BookId(1),
            source: mobi,
            blob: converted.clone(),
            size: 22,
            converter: 1,
            notes: Vec::new(),
        }])
        .unwrap();
    converted
}

fn reading_file(store: &Store) -> String {
    let detail = store
        .cache()
        .book(BookId(1), store.blobs())
        .unwrap()
        .unwrap();
    let reading = detail.reading_epub().unwrap().content_hash.clone();
    let query: Vec<(BookId, String)> = store
        .cache()
        .reading_epubs()
        .unwrap()
        .into_iter()
        .map(|(book, blob)| (book, blob.hash))
        .collect();
    assert_eq!(
        query,
        [(BookId(1), reading.clone())],
        "the query of the cache gives the same reading file"
    );
    reading
}

#[test]
fn a_mobi_added_after_the_epub_3_does_not_change_the_reading_file() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = open(dir.path());
    added(&mut store);
    let epub = add_epub3(&mut store);
    assert_eq!(reading_file(&store), epub.hash);
    add_mobi(&mut store);
    assert_eq!(
        reading_file(&store),
        epub.hash,
        "the reader leaves the EPUB 3 that it read for the conversion of the MOBI"
    );
}

#[test]
fn an_epub_3_added_after_the_mobi_does_not_change_the_reading_file() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = open(dir.path());
    added(&mut store);
    let converted = add_mobi(&mut store);
    assert_eq!(reading_file(&store), converted.hash);
    add_epub3(&mut store);
    assert_eq!(
        reading_file(&store),
        converted.hash,
        "the reader leaves the conversion of the MOBI that it read for the new EPUB 3"
    );
}

/// The time of a record never decides the order of the records (`docs/storage.md`, "Log"):
/// a MOBI that joins the book after a jump of the clock back by a day still
/// joins it after the EPUB 3, and the reader stays in the EPUB 3.
#[test]
fn a_mobi_added_after_the_clock_went_back_does_not_change_the_reading_file() {
    let dir = tempfile::tempdir().unwrap();
    let time = StepClock::at(1_700_000_000_000, 0);
    let mut store = Store::open(
        &dir.path().join("library"),
        &dir.path().join("cache").join("index.db"),
        time.clone(),
        "owner-1",
    )
    .unwrap();
    added(&mut store);
    let epub = add_epub3(&mut store);
    time.advance(-86_400);
    add_mobi(&mut store);
    assert_eq!(
        reading_file(&store),
        epub.hash,
        "the clock that went back moved the reader to the conversion of the MOBI"
    );
}
