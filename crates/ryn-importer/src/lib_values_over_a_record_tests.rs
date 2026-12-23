//! A value of a custom column that is too long for a record of the log: the import leaves it
//! out with a warning, and the book and its other values come over.

use super::*;

use ryn_fixtures::calibre;
use ryn_store::SystemClock;
use ryn_store::log::MAX_RECORD_BYTES;

/// Adds the custom column `label` of the type "comments" (its table is
/// `custom_column_<id>`), with a value of `size` bytes for `book`.
fn add_column(conn: &Connection, id: i64, label: &str, book: i64, size: usize) {
    conn.execute_batch(&format!(
        "INSERT INTO custom_columns (id, label, name, datatype, is_multiple, normalized)
           VALUES ({id}, '{label}', '{label}', 'comments', 0, 0);
         CREATE TABLE custom_column_{id} (id INTEGER PRIMARY KEY, book INTEGER, value TEXT,
           UNIQUE(book));
         INSERT INTO custom_column_{id} (book, value)
           VALUES ({book}, printf('%.*c', {size}, 'x'));"
    ))
    .unwrap();
}

#[test]
fn a_custom_value_too_long_for_a_record_is_skipped_and_its_book_stays() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("Calibre Library");
    calibre::write_standard_library(&source);
    // The last book of the import: its records are the end of the log.
    let last = CalibreLibrary::open(&source)
        .unwrap()
        .rows
        .last()
        .unwrap()
        .id;
    let conn = Connection::open(source.join("metadata.db")).unwrap();
    add_column(&conn, 900, "long_notes", last, 2 * 1024 * 1024);
    add_column(&conn, 901, "too_long_notes", last, MAX_RECORD_BYTES + 1);
    drop(conn);

    let open = || {
        Store::open(
            &dir.path().join("data"),
            &dir.path().join("cache/index.db"),
            Arc::new(SystemClock),
            "owner-1",
        )
        .unwrap()
    };
    let mut store = open();
    let summary = import_library(&source, &mut store).unwrap();
    drop(store);
    let store = open();
    let book = store
        .cache()
        .book(BookId(last as u64), store.blobs())
        .unwrap()
        .expect("the book is gone after the next open");
    assert_eq!(
        book.extra.get("#long_notes").map(String::len),
        Some(2 * 1024 * 1024)
    );
    assert_eq!(book.extra.get("#too_long_notes"), None);
    let named: Vec<&String> = summary
        .warnings
        .iter()
        .filter(|w| w.contains("_notes"))
        .collect();
    assert_eq!(named.len(), 1, "{named:?}");
    assert!(named[0].contains("#too_long_notes"), "{named:?}");
}
