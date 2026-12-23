//! The reading file of a book with two originals: the reader stays in the file of the
//! original that joined the book first, so a later format never moves the reading place
//! and the highlights to other chapters.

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

/// A PDF without a conversion.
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

/// The conversion of the PDF ends. Returns the converted EPUB 3.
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

/// The time of a record never decides the order of the records: a MOBI that
/// joins the book after a jump of the clock back by a day still joins it after the EPUB 3,
/// and the reader stays in the EPUB 3.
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
