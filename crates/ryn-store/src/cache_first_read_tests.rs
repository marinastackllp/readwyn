//! The first read of a large library
//! (`crates/ryn-store/src/cache.rs`, module doc, "The first read of a library").
use std::sync::Arc;

use ryn_api::{BookId, Timestamp};

use super::*;
use crate::{Event, Store, SystemClock};

/// SQLite reads the cache file through a memory map: the first list of a library then
/// costs no copy of each page into the page cache of the connection.
#[test]
fn the_cache_reads_its_file_through_a_memory_map() {
    let dir = tempfile::tempdir().unwrap();
    let (cache, _) = Cache::open(&dir.path().join("index.db")).unwrap();
    let size: i64 = cache
        .conn
        .query_row("PRAGMA mmap_size", [], |r| r.get(0))
        .unwrap();
    assert_eq!(size, MMAP_BYTES);
}

/// The genre of a book needs only its chosen section, its genres, and its tags:
/// `genre_rows` reads them without the other columns of `library_3d_rows`, and gives
/// the same values.
#[test]
fn the_genre_rows_give_the_section_genres_and_tags_of_the_3d_rows() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(
        &dir.path().join("data"),
        &dir.path().join("cache/index.db"),
        Arc::new(SystemClock),
        "owner-1",
    )
    .unwrap();
    let added = |book: u64, title: &str| Event::BookAdded {
        book: BookId(book),
        title: title.into(),
        authors: vec!["Someone".into()],
        added_at: Timestamp(10),
    };
    store
        .append(vec![
            added(1, "Dune"),
            Event::GenresSet {
                book: BookId(1),
                genres: vec!["Science Fiction".into(), "Fiction".into()],
            },
            Event::TagsSet {
                book: BookId(1),
                tags: vec!["Novela".into()],
            },
            added(2, "Emma"),
            Event::SectionChosen {
                book: BookId(2),
                genre: Some("poetry".into()),
            },
            added(3, "Plain"),
            added(4, "Gone"),
            Event::TagsSet {
                book: BookId(4),
                tags: vec!["Horror".into()],
            },
            Event::BookRemoved { book: BookId(4) },
        ])
        .unwrap();
    let cache = store.cache();
    let expected: Vec<GenreRow> = cache
        .library_3d_rows()
        .unwrap()
        .into_iter()
        .map(|r| GenreRow {
            id: r.id,
            section_chosen: r.section_chosen,
            genres: r.genres,
            tags: r.tags,
        })
        .collect();
    assert_eq!(expected.len(), 3, "the removed book is not in the rows");
    assert_eq!(cache.genre_rows().unwrap(), expected);
}

fn highlight(book: u64, id: &str, note: Option<&str>) -> Event {
    Event::AnnotationSet {
        book: BookId(book),
        id: id.into(),
        kind: if note.is_some() {
            ryn_api::AnnotationKind::Note
        } else {
            ryn_api::AnnotationKind::Highlight
        },
        text: format!("Text of {id}"),
        note: note.map(str::to_owned),
        chapter_title: None,
        chapter_index: Some(1),
        chapter_progress: 0.5,
        position: "span#kobo.1.1:0-span#kobo.1.2:5".into(),
        created: Some(Timestamp(10)),
        modified: Some(Timestamp(10)),
        source: "kobo".into(),
        color: ryn_api::HighlightColor::default(),
        context: None,
        anchor: None,
        location: None,
    }
}

/// The counts of highlights and notes and the readable flag come from one pass over each
/// table in a long list (more than `FULL_SCAN_ROWS` books), and from the books of the
/// list in a short one. Both give the same values.
#[test]
fn a_long_and_a_short_list_give_the_same_counts_and_readable_flag() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(
        &dir.path().join("data"),
        &dir.path().join("cache/index.db"),
        Arc::new(SystemClock),
        "owner-1",
    )
    .unwrap();
    let epub = store.put_blob_bytes(b"an epub", "epub").unwrap();
    let mobi = store.put_blob_bytes(b"a mobi", "mobi").unwrap();
    let converted = store.put_blob_bytes(b"a converted epub", "epub").unwrap();
    let other = store.put_blob_bytes(b"another mobi", "mobi").unwrap();
    let format = |book: u64, format: ryn_api::Format, blob: &BlobRef| Event::FormatAdded {
        book: BookId(book),
        format,
        blob: blob.clone(),
        size: 9,
        original_name: None,
    };
    let mut events: Vec<Event> = (1..=FULL_SCAN_ROWS as u64 + 20)
        .map(|book| Event::BookAdded {
            book: BookId(book),
            title: format!("Book {book}"),
            authors: vec!["Someone".into()],
            added_at: Timestamp(book as i64),
        })
        .collect();
    events.extend([
        format(1, ryn_api::Format::Epub, &epub),
        highlight(1, "a", Some("Litany")),
        highlight(1, "b", None),
        highlight(1, "c", Some("   ")),
        format(2, ryn_api::Format::Mobi, &mobi),
        Event::ConversionAdded {
            book: BookId(2),
            source: mobi.clone(),
            blob: converted,
            size: 9,
            converter: 1,
            notes: Vec::new(),
        },
        format(3, ryn_api::Format::Mobi, &other),
        highlight(3, "d", Some("A note")),
    ]);
    store.append(events).unwrap();
    let cache = store.cache();
    let values = |rows: &[ryn_api::BookRow]| -> Vec<(u64, u32, u32, bool)> {
        let mut values: Vec<_> = rows
            .iter()
            .filter(|r| r.id.0 <= 4)
            .map(|r| (r.id.0, r.highlights, r.notes, r.readable))
            .collect();
        values.sort_unstable();
        values
    };
    let expected = vec![
        (1, 3, 1, true),
        (2, 0, 0, true),
        (3, 1, 1, false),
        (4, 0, 0, false),
    ];
    let long = cache
        .list_books(&ryn_api::BookQuery::default(), store.blobs())
        .unwrap();
    assert!(long.len() > FULL_SCAN_ROWS);
    assert_eq!(values(&long), expected, "the long list");
    let short = cache
        .book_rows(&[BookId(1), BookId(2), BookId(3), BookId(4)], store.blobs())
        .unwrap();
    assert_eq!(values(&short), expected, "the short list");
}

/// The query of a list reads only the table of the books: no query for each book
/// (`crates/ryn-store/src/cache.rs`, module doc, "The first read of a library").
#[test]
fn the_query_of_a_list_has_no_query_for_each_book() {
    let dir = tempfile::tempdir().unwrap();
    let (cache, _) = Cache::open(&dir.path().join("index.db")).unwrap();
    let mut stmt = cache
        .conn
        .prepare(&format!(
            "EXPLAIN QUERY PLAN SELECT {BOOK_COLUMNS} FROM books b WHERE b.removed = 0"
        ))
        .unwrap();
    let plan: Vec<String> = stmt
        .query_map([], |r| r.get::<_, String>(3))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert!(
        !plan.iter().any(|step| step.contains("CORRELATED")),
        "{plan:?}"
    );
}

/// The app quits without a close of its caches, and the next open moves the write-ahead
/// log into the database (`Cache::open`). SQLite moves the log at `WAL_PAGES` pages, not
/// at the default 1,000 (4 MB): a log of 1.8 MB that a run left made the next first open
/// of a library of 10,000 books take 24 ms in `readwyn-vm`, in place of 1 to 6 ms.
#[test]
fn the_cache_moves_its_log_into_the_database_at_a_small_size() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("index.db");
    let (cache, _) = Cache::open(&path).unwrap();
    let pages: i64 = cache
        .conn
        .query_row("PRAGMA wal_autocheckpoint", [], |r| r.get(0))
        .unwrap();
    assert_eq!(pages, WAL_PAGES);
    // Many writes leave at most about `WAL_PAGES` pages in the log after a stop.
    cache
        .conn
        .execute_batch("CREATE TABLE filler (x BLOB);")
        .unwrap();
    for _ in 0..400 {
        cache
            .conn
            .execute("INSERT INTO filler VALUES (randomblob(4000))", [])
            .unwrap();
    }
    std::mem::forget(cache);
    let conn = rusqlite::Connection::open(&path).unwrap();
    let (_, frames, _): (i64, i64, i64) = conn
        .query_row("PRAGMA wal_checkpoint(PASSIVE)", [], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?))
        })
        .unwrap();
    assert!(frames <= 2 * WAL_PAGES, "{frames} frames in the log");
}
