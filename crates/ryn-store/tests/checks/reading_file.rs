use std::path::Path;

use ryn_api::conversion::ConversionFailure;
use ryn_api::{AnnotationKind, BookId, Format, HighlightColor, Timestamp};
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

fn add_epub2(store: &mut Store) -> BlobRef {
    let epub = store.put_blob_bytes(b"the epub 2", "epub").unwrap();
    let converted = store
        .put_blob_bytes(b"the epub 3 of the epub 2", "epub")
        .unwrap();
    store
        .append(vec![Event::FormatAdded {
            book: BookId(1),
            format: Format::Epub,
            blob: epub.clone(),
            size: 10,
            original_name: None,
        }])
        .unwrap();
    store
        .append(vec![Event::ConversionAdded {
            book: BookId(1),
            source: epub,
            blob: converted.clone(),
            size: 24,
            converter: 1,
            notes: Vec::new(),
        }])
        .unwrap();
    converted
}

fn add_pdf(store: &mut Store) -> BlobRef {
    let pdf = store.put_blob_bytes(b"the pdf", "pdf").unwrap();
    store
        .append(vec![Event::FormatAdded {
            book: BookId(1),
            format: Format::Pdf,
            blob: pdf.clone(),
            size: 7,
            original_name: None,
        }])
        .unwrap();
    pdf
}

fn convert_pdf(store: &mut Store, pdf: BlobRef) -> BlobRef {
    let converted = store
        .put_blob_bytes(b"the epub 3 of the pdf", "epub")
        .unwrap();
    store
        .append(vec![Event::ConversionAdded {
            book: BookId(1),
            source: pdf,
            blob: converted.clone(),
            size: 21,
            converter: 2,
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

#[test]
fn a_conversion_that_ends_after_the_user_read_the_epub_3_does_not_change_the_reading_file() {
    let position = Event::ReadingPositionSet {
        book: BookId(1),
        chapter: "text/3.xhtml".into(),
        offset: 40,
        at: Timestamp(2),
    };
    let bookmark = Event::BookmarkSet {
        book: BookId(1),
        id: "b1".into(),
        chapter: "text/3.xhtml".into(),
        offset: 40,
        title: None,
        text: "A beginning".into(),
        created: Timestamp(2),
    };
    let highlight = Event::AnnotationSet {
        book: BookId(1),
        id: "h1".into(),
        kind: AnnotationKind::Highlight,
        text: "A beginning".into(),
        note: None,
        chapter_title: None,
        chapter_index: Some(3),
        chapter_progress: 0.,
        position: String::new(),
        created: Some(Timestamp(2)),
        modified: None,
        source: ryn_api::SOURCE_MAC.into(),
        color: HighlightColor::Yellow,
        context: None,
        anchor: None,
        location: None,
    };
    for (what, event) in [
        ("place", position),
        ("bookmark", bookmark),
        ("highlight", highlight),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let mut store = open(dir.path());
        added(&mut store);
        let pdf = add_pdf(&mut store);
        let epub = add_epub3(&mut store);
        store
            .append(vec![Event::ConversionFailed {
                book: BookId(1),
                source: pdf.clone(),
                converter: 1,
                reason: ConversionFailure::Drm,
            }])
            .unwrap();
        assert_eq!(reading_file(&store), epub.hash);
        store.append(vec![event]).unwrap();
        convert_pdf(&mut store, pdf);
        assert_eq!(
            reading_file(&store),
            epub.hash,
            "the reader leaves the EPUB 3 that holds the {what} for the conversion of the PDF"
        );
    }
}

#[test]
fn a_book_that_nobody_read_gets_the_conversion_of_its_first_file() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = open(dir.path());
    added(&mut store);
    let pdf = add_pdf(&mut store);
    add_epub3(&mut store);
    let converted = convert_pdf(&mut store, pdf);
    assert_eq!(reading_file(&store), converted.hash);
}

#[test]
fn the_original_of_a_book_with_two_conversions_is_the_one_that_the_reading_file_was_made_from() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = open(dir.path());
    added(&mut store);
    let converted = add_mobi(&mut store);
    add_epub2(&mut store);
    assert_eq!(reading_file(&store), converted.hash);
    let detail = store
        .cache()
        .book(BookId(1), store.blobs())
        .unwrap()
        .unwrap();
    assert_eq!(detail.files.len(), 4);
    assert_eq!(detail.converted_original().unwrap().format, Format::Mobi);
}

#[test]
fn a_reading_file_that_is_an_original_has_no_other_original() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = open(dir.path());
    added(&mut store);
    let epub = add_epub3(&mut store);
    add_mobi(&mut store);
    assert_eq!(reading_file(&store), epub.hash);
    let detail = store
        .cache()
        .book(BookId(1), store.blobs())
        .unwrap()
        .unwrap();
    assert!(detail.converted_original().is_none());
}
