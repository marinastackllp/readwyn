//! calibre keeps a comma of an author name as "|" in `authors.name` of `metadata.db`:
//! "Martin Luther King, Jr." is stored as "Martin Luther King| Jr." (calibre 8, seen with
//! `calibredb add --authors "Martin Luther King, Jr."` and `sqlite3`). "Import from
//! calibre" gives the reader the name that calibre shows, with its comma.

use std::sync::Arc;

use ryn_api::BookId;
use ryn_fixtures::calibre;
use ryn_store::{Store, SystemClock};

#[test]
fn an_author_name_with_a_comma_keeps_its_comma_after_the_import() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("Calibre Library");
    calibre::write_standard_library(&source);
    {
        // Book 3 gets the author as calibre writes it into its database.
        let conn = rusqlite::Connection::open(source.join("metadata.db")).unwrap();
        conn.execute(
            "INSERT INTO authors (name, sort) VALUES ('Martin Luther King| Jr.', 'Martin Luther King, Jr.')",
            [],
        )
        .unwrap();
        let author = conn.last_insert_rowid();
        conn.execute(
            "UPDATE books SET title = 'Strength to Love', author_sort = 'Martin Luther King, Jr.' WHERE id = 3",
            [],
        )
        .unwrap();
        conn.execute(
            "UPDATE books_authors_link SET author = ?1 WHERE book = 3",
            [author],
        )
        .unwrap();
    }
    let mut store = Store::open(
        &dir.path().join("data"),
        &dir.path().join("cache/index.db"),
        Arc::new(SystemClock),
        "owner-1",
    )
    .unwrap();
    ryn_importer::import_library(&source, &mut store).unwrap();

    let book = store
        .cache()
        .book(BookId(3), store.blobs())
        .unwrap()
        .expect("book 3 was imported");
    assert_eq!(
        book.row.authors,
        ["Martin Luther King, Jr."],
        "the import keeps calibre's stored form of an author name with \
         a comma (\"|\" for \",\"), so the library shows a wrong author name"
    );
}
