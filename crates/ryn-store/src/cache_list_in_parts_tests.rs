//! The list of a large library in parts (`Cache::rows_in_parts`, `docs/storage.md`, "The
//! first read of a library").
use std::sync::Arc;

use ryn_api::{BookId, BookQuery, Filter, Format, ReadingStatus, SortKey, StatusFilter, Timestamp};

use super::*;
use crate::{Event, Store, SystemClock};

/// A library of more than `PARALLEL_ROWS` books, with lists, formats, a conversion,
/// highlights, and removed books on books of each part.
fn large_store(dir: &std::path::Path) -> Store {
    let mut store = Store::open(
        &dir.join("data"),
        &dir.join("cache/index.db"),
        Arc::new(SystemClock),
        "owner-1",
    )
    .unwrap();
    let epub = store.put_blob_bytes(b"an epub", "epub").unwrap();
    let mobi = store.put_blob_bytes(b"a mobi", "mobi").unwrap();
    let converted = store.put_blob_bytes(b"a converted epub", "epub").unwrap();
    let count = PARALLEL_ROWS as u64 + 300;
    // A few IDs far from the others: the parts split the IDs by their count, not by
    // their values.
    let ids = (1..=count).chain([(1 << 40) - 7, 1 << 40]);
    let mut events = Vec::new();
    for book in ids {
        events.push(Event::BookAdded {
            book: BookId(book),
            title: format!("Book {}", book % 500),
            authors: if book % 9 == 0 {
                vec!["Second".into(), "First".into()]
            } else {
                vec![format!("Author {}", book % 40)]
            },
            added_at: Timestamp(((book * 7919) % 1000) as i64),
        });
        if book % 3 == 0 {
            events.push(Event::ShelfAdded {
                book: BookId(book),
                shelf: format!("Shelf {}", book % 4),
            });
        }
        if book % 5 == 0 {
            events.push(Event::LanguagesSet {
                book: BookId(book),
                languages: vec!["eng".into(), "deu".into()],
            });
        }
        if book % 7 == 0 {
            events.push(Event::RatingSet {
                book: BookId(book),
                rating: Some((book % 20 + 1) as u8),
                at: Timestamp(5),
            });
        }
        if book % 11 == 0 {
            events.push(Event::StatusSet {
                book: BookId(book),
                status: Some(ReadingStatus::CurrentlyReading),
            });
        }
        if book % 13 == 0 {
            events.push(Event::FormatAdded {
                book: BookId(book),
                format: Format::Epub,
                blob: epub.clone(),
                size: 9,
                original_name: None,
            });
        }
        if book % 17 == 0 {
            events.push(Event::FormatAdded {
                book: BookId(book),
                format: Format::Mobi,
                blob: mobi.clone(),
                size: 9,
                original_name: None,
            });
            if book % 2 == 0 {
                events.push(Event::ConversionAdded {
                    book: BookId(book),
                    source: mobi.clone(),
                    blob: converted.clone(),
                    size: 9,
                    converter: 1,
                    notes: Vec::new(),
                });
            }
        }
        if book % 19 == 0 {
            events.push(Event::ProgressRecorded {
                book: BookId(book),
                percent: (book % 100) as f32,
                source: None,
                at: Timestamp(2000 + book as i64),
            });
        }
        if book % 29 == 0 {
            events.push(Event::BookRemoved { book: BookId(book) });
        }
    }
    store.append(events).unwrap();
    store
}

/// The list in parts gives the rows of the list on one connection, with their lists and
/// counts, in the same order.
#[test]
fn a_list_in_parts_gives_the_rows_of_the_list_on_one_connection() {
    let dir = tempfile::tempdir().unwrap();
    let store = large_store(dir.path());
    let cache = store.cache();
    // A helper that does not open makes the list read on one connection: the test would
    // then compare one connection with itself.
    let helper = list_helper(cache.path()).unwrap();
    let books: i64 = helper
        .query_row("SELECT COUNT(*) FROM books", [], |r| r.get(0))
        .unwrap();
    assert!(books as usize > PARALLEL_ROWS);
    drop(helper);
    let queries = [
        (SortKey::DateAdded, true, Filter::default()),
        (SortKey::Recent, true, Filter::default()),
        (SortKey::Title, false, Filter::default()),
        (SortKey::Rating, true, Filter::default()),
        (SortKey::PercentRead, false, Filter::default()),
        (
            SortKey::DateAdded,
            true,
            Filter {
                status: Some(StatusFilter::NoStatus),
                ..Filter::default()
            },
        ),
    ];
    for (sort, descending, filter) in queries {
        let query = BookQuery {
            sort,
            descending,
            filter,
            ..BookQuery::default()
        };
        let in_parts = cache
            .list_books_scoped(&query, &BookScope::default(), store.blobs())
            .unwrap();
        assert!(in_parts.len() >= PARALLEL_ROWS, "{sort:?}: a list in parts");
        // `book_rows` reads on the connection of the cache alone.
        let ids = cache
            .list_book_ids_scoped(&query, &BookScope::default())
            .unwrap();
        let one = cache.book_rows(&ids, store.blobs()).unwrap();
        assert_eq!(in_parts, one, "{sort:?} {descending}");
    }
    let rows = cache
        .list_books(&BookQuery::default(), store.blobs())
        .unwrap();
    let row = |id: u64| rows.iter().find(|row| row.id.0 == id).unwrap();
    assert_eq!(row(18).authors, ["Second", "First"]);
    assert_eq!(row(15).shelves, ["Shelf 3"]);
    assert!(row(34).readable, "a converted MOBI");
    assert!(!row(17).readable, "a MOBI without a conversion");
    assert!(rows.iter().all(|row| row.id.0 % 29 != 0), "no removed book");
    assert!(rows.iter().any(|row| row.id.0 == 1 << 40));
}
