use std::collections::HashMap;
use std::path::{Path, PathBuf};

use ryn_api::{
    AnnotationAnchor, AnnotationContext, AnnotationKind, AnnotationLocation, BookId, Format,
    HighlightColor, ReadingPosition, SyncDirection, Timestamp,
};
use ryn_store::{AnnotationCapture, BlobRef, Event, Store};

use crate::test_library::{added, dirs, open, titles, try_open};

const POSITION: &str = "span#kobo.1.1:0-span#kobo.1.2:5";

fn annotation(id: &str, color: HighlightColor) -> Event {
    Event::AnnotationSet {
        book: BookId(1),
        id: id.into(),
        kind: AnnotationKind::Highlight,
        text: format!("Highlight {id}."),
        note: None,
        chapter_title: Some("Part 1".into()),
        chapter_index: Some(1),
        chapter_progress: 0.5,
        position: POSITION.into(),
        created: Some(Timestamp(10)),
        modified: Some(Timestamp(10)),
        source: "kobo".into(),
        color,
        context: None,
        anchor: None,
        location: None,
    }
}

#[test]
fn mut_annotation_capture_reads_the_context_after_apart_from_before() {
    let d = dirs();
    let mut store = open(&d);
    let context = AnnotationContext {
        before: "Text before.".into(),
        after: "Text after.".into(),
        notes: vec![],
    };
    let anchor = AnnotationAnchor {
        chapter: "OEBPS/ch1.xhtml".into(),
        start: 3,
        end: 17,
        rules: 2,
        book_hash: "cd".repeat(32),
        before: "anchor before".into(),
        after: "anchor after".into(),
    };
    let location = AnnotationLocation {
        position: 0.5,
        print_page: Some("42".into()),
    };
    let mut event = annotation("h", HighlightColor::Yellow);
    if let Event::AnnotationSet {
        context: c,
        anchor: a,
        location: l,
        ..
    } = &mut event
    {
        *c = Some(context.clone());
        *a = Some(anchor.clone());
        *l = Some(location.clone());
    }
    store.append(vec![added(1, "Dune"), event]).unwrap();
    let notes = store
        .cache()
        .book(BookId(1), store.blobs())
        .unwrap()
        .unwrap()
        .annotations;
    assert_eq!(notes.len(), 1);
    assert_eq!(notes[0].context.as_ref(), Some(&context));
    assert_eq!(notes[0].anchor.as_ref(), Some(&anchor));
    assert_eq!(notes[0].location.as_ref(), Some(&location));
    let captures = store.cache().annotation_captures(BookId(1)).unwrap();
    assert_eq!(
        captures.get("h"),
        Some(&AnnotationCapture {
            context: Some(context),
            anchor: Some(anchor),
            location: Some(location),
        })
    );
}

#[test]
fn mut_a_sync_to_the_device_keeps_its_direction() {
    let d = dirs();
    let mut store = open(&d);
    store
        .append(vec![Event::SyncApplied {
            peer: "kobo:1".into(),
            direction: Some(SyncDirection::ToDevice),
            changes: 3,
            unticked: 0,
            left_out: 0,
            at: Timestamp(100),
        }])
        .unwrap();
    let recent = store.cache().recent_syncs(1).unwrap();
    assert_eq!(recent.len(), 1);
    assert_eq!(recent[0].direction, Some(SyncDirection::ToDevice));
}

#[test]
fn mut_an_applied_segment_is_not_read_again() {
    let d = dirs();
    let mut store = open(&d);
    store
        .append(vec![added(1, "Dune"), added(2, "Emma")])
        .unwrap();
    drop(store);
    drop(open(&d));
    let segment: PathBuf = d.data.join("log/000001.jsonl");
    let mut bytes = std::fs::read(&segment).unwrap();
    let at = bytes.windows(4).position(|w| w == b"Dune").unwrap();
    bytes[at + 3] = b'f';
    std::fs::write(&segment, &bytes).unwrap();
    assert!(ryn_store::log::read_segment(Path::new(&segment)).is_err());
    let store = try_open(&d).expect("an applied segment is not read again");
    assert_eq!(titles(&store), ["Dune", "Emma"]);
}

#[test]
fn mut_book_exists_only_for_a_book_that_is_not_removed() {
    let d = dirs();
    let mut store = open(&d);
    store
        .append(vec![
            added(1, "Dune"),
            added(2, "Emma"),
            Event::BookRemoved { book: BookId(2) },
        ])
        .unwrap();
    let cache = store.cache();
    assert!(cache.book_exists(BookId(1)).unwrap());
    assert!(!cache.book_exists(BookId(2)).unwrap());
    assert!(!cache.book_exists(BookId(9)).unwrap());
}

#[test]
fn mut_blobs_of_removed_books_lists_the_file_of_a_removed_book() {
    let d = dirs();
    let mut store = open(&d);
    let dune = store.put_blob_bytes(b"dune", "epub").unwrap();
    let emma = store.put_blob_bytes(b"emma", "epub").unwrap();
    store
        .append(vec![
            added(1, "Dune"),
            Event::FormatAdded {
                book: BookId(1),
                format: Format::Epub,
                blob: dune.clone(),
                size: 4,
                original_name: None,
            },
            added(2, "Emma"),
            Event::FormatAdded {
                book: BookId(2),
                format: Format::Epub,
                blob: emma,
                size: 4,
                original_name: None,
            },
            Event::BookRemoved { book: BookId(1) },
        ])
        .unwrap();
    assert_eq!(store.cache().blobs_of_removed_books().unwrap(), vec![dune]);
}

#[test]
fn mut_needs_conversion_until_the_conversion_is_recorded() {
    let d = dirs();
    let mut store = open(&d);
    let mobi = store.put_blob_bytes(b"mobi book", "mobi").unwrap();
    let epub = store.put_blob_bytes(b"converted", "epub").unwrap();
    store
        .append(vec![
            added(1, "Dune"),
            Event::FormatAdded {
                book: BookId(1),
                format: Format::Mobi,
                blob: mobi.clone(),
                size: 9,
                original_name: None,
            },
        ])
        .unwrap();
    assert!(store.cache().needs_conversion(BookId(1), &mobi, 1).unwrap());
    store
        .append(vec![Event::ConversionAdded {
            book: BookId(1),
            source: mobi.clone(),
            blob: epub,
            size: 9,
            converter: 1,
            notes: Vec::new(),
        }])
        .unwrap();
    assert!(!store.cache().needs_conversion(BookId(1), &mobi, 1).unwrap());
}

#[test]
fn only_the_lost_conversion_does_not_count_for_a_conversion_again() {
    let d = dirs();
    let mut store = open(&d);
    let mobi = store.put_blob_bytes(b"mobi book", "mobi").unwrap();
    let lost = store.put_blob_bytes(b"lost", "epub").unwrap();
    let other = store.put_blob_bytes(b"other", "epub").unwrap();
    let source = mobi.clone();
    let converted = |blob: &BlobRef| Event::ConversionAdded {
        book: BookId(1),
        source: source.clone(),
        blob: blob.clone(),
        size: 4,
        converter: 1,
        notes: Vec::new(),
    };
    let again = |store: &Store, lost: Option<&BlobRef>| {
        let cache = store.cache();
        cache.needs_conversion_again(BookId(1), &mobi, 1, lost)
    };
    let format = Event::FormatAdded {
        book: BookId(1),
        format: Format::Mobi,
        blob: mobi.clone(),
        size: 9,
        original_name: None,
    };
    store.append(vec![added(1, "Dune"), format]).unwrap();
    let failed = Event::ConversionFailed {
        book: BookId(1),
        source: source.clone(),
        converter: 1,
        reason: ryn_api::conversion::ConversionFailure::ConverterFailed,
    };
    store.append(vec![failed]).unwrap();
    assert!(again(&store, None).unwrap());
    assert!(!store.cache().needs_conversion(BookId(1), &mobi, 1).unwrap());
    store.append(vec![converted(&lost)]).unwrap();
    assert!(again(&store, Some(&lost)).unwrap());
    assert!(!again(&store, None).unwrap());
    store.append(vec![converted(&other)]).unwrap();
    assert!(!again(&store, Some(&lost)).unwrap());
}

#[test]
fn mut_extra_values_give_the_value_of_each_book_with_the_key() {
    let d = dirs();
    let mut store = open(&d);
    store
        .append(vec![
            added(1, "Dune"),
            added(2, "Emma"),
            Event::ExtraSet {
                book: BookId(1),
                key: "#genre".into(),
                value: Some("Space opera".into()),
            },
            Event::ExtraSet {
                book: BookId(2),
                key: "#other".into(),
                value: Some("Other".into()),
            },
        ])
        .unwrap();
    assert_eq!(
        store.cache().extra_values("#genre").unwrap(),
        HashMap::from([(BookId(1), "Space opera".to_owned())])
    );
}

#[test]
fn mut_device_paths_read_back_by_path_and_by_device() {
    let d = dirs();
    let mut store = open(&d);
    store
        .append(vec![
            added(1, "Dune"),
            Event::DevicePathSet {
                book: BookId(1),
                device: "kobo:1".into(),
                path: Some("Books/Dune.kepub.epub".into()),
            },
        ])
        .unwrap();
    let cache = store.cache();
    assert_eq!(
        cache
            .book_at_device_path("kobo:1", "Books/Dune.kepub.epub")
            .unwrap(),
        Some(BookId(1))
    );
    assert_eq!(
        cache.device_paths("kobo:1").unwrap(),
        vec![(BookId(1), "Books/Dune.kepub.epub".to_owned())]
    );
}

#[test]
fn mut_annotation_colors_and_positions_read_back() {
    let d = dirs();
    let mut store = open(&d);
    store
        .append(vec![
            added(1, "Dune"),
            annotation("g", HighlightColor::Green),
            annotation("n", HighlightColor::Pink),
        ])
        .unwrap();
    let cache = store.cache();
    let colors: HashMap<String, HighlightColor> = cache
        .book(BookId(1), store.blobs())
        .unwrap()
        .unwrap()
        .annotations
        .into_iter()
        .map(|a| (a.id, a.color))
        .collect();
    assert_eq!(
        colors,
        HashMap::from([
            ("g".to_owned(), HighlightColor::Green),
            ("n".to_owned(), HighlightColor::Pink),
        ])
    );
    assert_eq!(
        cache.annotation_position(BookId(1), "g").unwrap(),
        Some(POSITION.to_owned())
    );
}

#[test]
fn mut_comic_hashes_give_the_hash_of_a_comic_archive() {
    let d = dirs();
    let mut store = open(&d);
    let cbz = store.put_blob_bytes(b"cbz comic", "cbz").unwrap();
    store
        .append(vec![
            added(1, "Saga"),
            Event::FormatAdded {
                book: BookId(1),
                format: Format::Cbz,
                blob: cbz.clone(),
                size: 9,
                original_name: None,
            },
        ])
        .unwrap();
    assert_eq!(
        store.cache().comic_hashes(BookId(1)).unwrap(),
        vec![cbz.hash]
    );
}

#[test]
fn mut_reading_position_and_service_sync_read_back() {
    let d = dirs();
    let mut store = open(&d);
    store
        .append(vec![
            added(1, "Dune"),
            Event::ReadingPositionSet {
                book: BookId(1),
                chapter: "OEBPS/ch2.xhtml".into(),
                offset: 1234,
                at: Timestamp(50),
            },
            Event::ServiceSynced {
                book: BookId(1),
                service: "goodreads".into(),
                at: Timestamp(1_700_000_000_000),
            },
        ])
        .unwrap();
    let cache = store.cache();
    assert_eq!(
        cache.reading_position(BookId(1)).unwrap(),
        Some(ReadingPosition {
            chapter: "OEBPS/ch2.xhtml".into(),
            offset: 1234,
        })
    );
    assert_eq!(
        cache.service_synced(BookId(1), "goodreads").unwrap(),
        Some(Timestamp(1_700_000_000_000))
    );
}

#[test]
fn mut_reading_epubs_give_the_epub_of_each_book() {
    let d = dirs();
    let mut store = open(&d);
    let epub = store.put_blob_bytes(b"epub book", "epub").unwrap();
    store
        .append(vec![
            added(1, "Dune"),
            Event::FormatAdded {
                book: BookId(1),
                format: Format::Epub,
                blob: epub.clone(),
                size: 9,
                original_name: None,
            },
            added(2, "Emma"),
        ])
        .unwrap();
    assert_eq!(
        store.cache().reading_epubs().unwrap(),
        vec![(BookId(1), epub)]
    );
}
