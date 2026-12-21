//! A calibre library from outside (`docs/security.md`): a `metadata.db` that links out of
//! the folder, a description of many MB, rows of `data` that repeat one file, a book on
//! thousands of shelves, and a `cover.jpg` that only starts like an image.

use super::*;

use ryn_fixtures::calibre;

/// The standard library with `sql` run on its `metadata.db`.
fn library_with(sql: &str) -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("Calibre Library");
    calibre::write_standard_library(&source);
    let conn = Connection::open(source.join("metadata.db")).unwrap();
    conn.execute_batch(sql).unwrap();
    (dir, source)
}

/// The records of the book with the calibre ID `id`, and the warnings of the book.
fn events_of(dir: &Path, library: &CalibreLibrary, id: i64) -> (Vec<Event>, Vec<String>) {
    let index = library.rows.iter().position(|row| row.id == id).unwrap();
    let blobs = BlobStore::new(dir.join("blobs"));
    let mut warnings = Vec::new();
    let events = library
        .book_events(index, &blobs, Timestamp(0), &mut warnings)
        .unwrap();
    (events, warnings)
}

/// The folder of the book `id` in the library.
fn book_folder(source: &Path, id: i64) -> PathBuf {
    let conn = Connection::open(source.join("metadata.db")).unwrap();
    let path: String = conn
        .query_row("SELECT path FROM books WHERE id = ?1", [id], |r| r.get(0))
        .unwrap();
    source.join(path)
}

#[cfg(unix)]
#[test]
fn a_metadata_db_that_links_out_of_the_folder_is_no_library() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("Calibre Library");
    calibre::write_standard_library(&source);
    let outside = dir.path().join("elsewhere.db");
    std::fs::rename(source.join("metadata.db"), &outside).unwrap();
    std::os::unix::fs::symlink(&outside, source.join("metadata.db")).unwrap();
    assert!(matches!(
        CalibreLibrary::open(&source),
        Err(ImportError::NotALibrary(_))
    ));

    // A link to a database inside the folder is the choice of the library.
    let inside = source.join("kept.db");
    std::fs::rename(&outside, &inside).unwrap();
    std::fs::remove_file(source.join("metadata.db")).unwrap();
    std::os::unix::fs::symlink(&inside, source.join("metadata.db")).unwrap();
    assert!(CalibreLibrary::open(&source).is_ok());
}

#[test]
fn a_description_over_its_limit_is_cut_with_a_warning() {
    let size = MAX_DESCRIPTION_BYTES + 1024;
    let (dir, source) = library_with(&format!(
        "INSERT OR REPLACE INTO comments (book, text) VALUES (3, printf('%.*c', {size}, 'x'));"
    ));
    let library = CalibreLibrary::open(&source).unwrap();
    let (events, warnings) = events_of(dir.path(), &library, 3);
    let description = events
        .iter()
        .find_map(|event| match event {
            Event::DescriptionSet {
                description: Some(text),
                ..
            } => Some(text.clone()),
            _ => None,
        })
        .unwrap();
    assert!(description.len() <= MAX_DESCRIPTION_BYTES + '…'.len_utf8());
    assert!(description.ends_with('…'));
    assert!(
        warnings.iter().any(|w| w.contains("description")),
        "{warnings:?}"
    );
}

#[test]
fn rows_of_data_that_repeat_one_file_give_one_file() {
    let (dir, source) = library_with(
        "ALTER TABLE data RENAME TO data_old;
         CREATE TABLE data (id INTEGER PRIMARY KEY, book INTEGER NOT NULL,
             format TEXT NOT NULL COLLATE NOCASE, uncompressed_size INTEGER NOT NULL,
             name TEXT NOT NULL);
         INSERT INTO data (book, format, uncompressed_size, name)
             SELECT book, format, uncompressed_size, name FROM data_old;
         DROP TABLE data_old;
         WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 500)
             INSERT INTO data (book, format, uncompressed_size, name)
             SELECT book, format, uncompressed_size, name FROM data, n WHERE book = 3;",
    );
    let library = CalibreLibrary::open(&source).unwrap();
    let (events, warnings) = events_of(dir.path(), &library, 3);
    let formats: Vec<Format> = events
        .iter()
        .filter_map(|event| match event {
            Event::FormatAdded { format, .. } => Some(*format),
            _ => None,
        })
        .collect();
    let mut once = formats.clone();
    once.sort();
    once.dedup();
    assert!(!formats.is_empty());
    assert_eq!(formats.len(), once.len(), "{formats:?}");
    assert!(warnings.len() < 5, "{warnings:?}");
}

#[test]
fn a_book_on_thousands_of_shelves_keeps_its_limit_with_a_warning() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("Calibre Library");
    calibre::write_standard_library(&source);
    {
        let conn = Connection::open(source.join("metadata.db")).unwrap();
        let column: i64 = conn
            .query_row(
                "SELECT id FROM custom_columns WHERE label = 'goodreads_shelves'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        let count = MAX_BOOK_SHELVES + 500;
        conn.execute_batch(&format!(
            "WITH RECURSIVE n(i) AS (SELECT 0 UNION ALL SELECT i + 1 FROM n WHERE i < {count} - 1)
                 INSERT INTO custom_column_{column} (value) SELECT printf('shelf-%05d', i) FROM n;
             INSERT INTO books_custom_column_{column}_link (book, value)
                 SELECT 2, id FROM custom_column_{column} WHERE value LIKE 'shelf-%';"
        ))
        .unwrap();
    }
    let library = CalibreLibrary::open(&source).unwrap();
    let (events, warnings) = events_of(dir.path(), &library, 2);
    let shelves: Vec<&str> = events
        .iter()
        .filter_map(|event| match event {
            Event::ShelfAdded { shelf, .. } => Some(shelf.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(shelves.len(), MAX_BOOK_SHELVES);
    assert!(
        warnings.iter().any(|w| w.contains("shelves")),
        "{warnings:?}"
    );
}

#[test]
fn a_cover_that_only_starts_like_an_image_is_skipped() {
    let (dir, source) = library_with("");
    // A GIF header before a PDF claims 20,517 x 17,988 pixels, far over a cover.
    let mut gif = b"GIF89a".to_vec();
    gif.extend_from_slice(b"%PDF-1.4\n1 0 obj << /Type /Catalog >> endobj\n");
    std::fs::write(book_folder(&source, 4).join("cover.jpg"), &gif).unwrap();
    // A JPEG signature before bytes of another kind.
    let mut jpeg = vec![0xFF, 0xD8, 0xFF, 0xE0];
    jpeg.extend_from_slice(b"\x89PNG\r\n\x1a\n not the rest of a JPEG");
    std::fs::write(book_folder(&source, 1).join("cover.jpg"), &jpeg).unwrap();
    let library = CalibreLibrary::open(&source).unwrap();
    for id in [4, 1] {
        let (events, warnings) = events_of(dir.path(), &library, id);
        assert!(
            !events
                .iter()
                .any(|event| matches!(event, Event::CoverSet { .. })),
            "{id}"
        );
        assert!(
            warnings.iter().any(|w| w.contains("not an image")),
            "{warnings:?}"
        );
    }
    // A real cover stays.
    let (events, _) = events_of(dir.path(), &library, 7);
    assert!(
        events
            .iter()
            .any(|event| matches!(event, Event::CoverSet { .. }))
    );
}
