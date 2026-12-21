//! "Import from calibre" stores an author "Last, First" as "First Last"
//! (`docs/features.md`, row 1). calibre keeps the comma of "Miller, Madeline" as "|" in
//! `authors.name` of `metadata.db` ("Miller| Madeline"); the library shows "Madeline
//! Miller", the form of the other authors.

use std::sync::Arc;

use ryn_api::BookId;
use ryn_fixtures::calibre;
use ryn_store::{Store, SystemClock};

#[test]
fn an_author_last_first_is_stored_first_last() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("Calibre Library");
    calibre::write_standard_library(&source);
    {
        // Book 3 gets the author as calibre writes "Miller, Madeline" into its database.
        let conn = rusqlite::Connection::open(source.join("metadata.db")).unwrap();
        conn.execute(
            "INSERT INTO authors (name, sort) VALUES ('Miller| Madeline', 'Miller, Madeline')",
            [],
        )
        .unwrap();
        let author = conn.last_insert_rowid();
        conn.execute(
            "UPDATE books SET title = 'Circe', author_sort = 'Miller, Madeline' WHERE id = 3",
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
    assert_eq!(book.row.authors, ["Madeline Miller"]);

    // The list of the scan gives the same name.
    let calibre = ryn_importer::CalibreLibrary::open(&source).unwrap();
    let listed = calibre
        .list()
        .into_iter()
        .find(|b| b.id == BookId(3))
        .expect("book 3 is listed");
    assert_eq!(listed.title, "Circe");
    assert_eq!(listed.authors, ["Madeline Miller"]);
}
