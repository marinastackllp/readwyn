//! A calibre library from outside (`docs/security.md`): a book with 1,000 rows of `data`
//! that each give a warning, a title of many KB in each warning, many identifiers of one
//! scheme, and one file of zeros under several formats through symbolic links.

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

fn formats(events: &[Event]) -> Vec<Format> {
    events
        .iter()
        .filter_map(|event| match event {
            Event::FormatAdded { format, .. } => Some(*format),
            _ => None,
        })
        .collect()
}

#[test]
fn a_book_gives_a_bounded_list_of_warnings_and_the_count_of_the_rest() {
    let (dir, source) = library_with(
        "WITH RECURSIVE n(i) AS (SELECT 0 UNION ALL SELECT i + 1 FROM n WHERE i < 999)
             INSERT INTO data (book, format, uncompressed_size, name)
             SELECT 12, 'X' || i, 1, 'Untitled Notes ' || i FROM n;",
    );
    let library = CalibreLibrary::open(&source).unwrap();
    let mut warnings = vec!["an earlier warning".to_owned()];
    let index = library.rows.iter().position(|row| row.id == 12).unwrap();
    let blobs = BlobStore::new(dir.path().join("blobs"));
    let events = library
        .book_events(index, &blobs, Timestamp(0), &mut warnings)
        .unwrap();
    assert_eq!(formats(&events), [Format::Epub]);
    assert_eq!(warnings.len(), 1 + MAX_BOOK_WARNINGS + 1, "{warnings:?}");
    assert_eq!(warnings[0], "an earlier warning");
    let last = warnings.last().unwrap();
    let rest = 1000 - MAX_BOOK_WARNINGS;
    assert!(last.contains(&format!("{rest} more warnings")), "{last}");
}

#[test]
fn a_warning_names_a_long_title_cut() {
    let (dir, source) = library_with(
        "UPDATE books SET title = 'Untitled Notes ' || hex(zeroblob(5000)) WHERE id = 12;
         INSERT INTO data (book, format, uncompressed_size, name)
             VALUES (12, 'X1', 1, 'Untitled Notes');",
    );
    let library = CalibreLibrary::open(&source).unwrap();
    let (_, warnings) = events_of(dir.path(), &library, 12);
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(
        warnings[0].starts_with("Untitled Notes 0000"),
        "{warnings:?}"
    );
    assert!(warnings[0].contains('…'));
    assert!(warnings[0].chars().count() < MAX_WARNING_NAME + 100);
}

#[test]
fn a_name_in_a_warning_is_cut_and_clean() {
    assert_eq!(warning_name("Dune"), "Dune");
    assert_eq!(warning_name("Du\u{202E}ne"), "Dune");
    let long = "x".repeat(MAX_WARNING_NAME + 1);
    let cut = warning_name(&long);
    assert_eq!(cut.chars().count(), MAX_WARNING_NAME + 1);
    assert!(cut.ends_with('…'));
    assert_eq!(
        warning_name(&"x".repeat(MAX_WARNING_NAME)).len(),
        MAX_WARNING_NAME
    );
}

#[test]
fn a_book_keeps_one_identifier_of_each_scheme() {
    let (dir, source) = library_with(
        "ALTER TABLE identifiers RENAME TO identifiers_old;
         CREATE TABLE identifiers (id INTEGER PRIMARY KEY, book INTEGER NOT NULL,
             type TEXT NOT NULL, val TEXT NOT NULL);
         INSERT INTO identifiers (book, type, val) SELECT book, type, val FROM identifiers_old;
         DROP TABLE identifiers_old;
         WITH RECURSIVE n(i) AS (SELECT 0 UNION ALL SELECT i + 1 FROM n WHERE i < 999)
             INSERT INTO identifiers (book, type, val) SELECT 7, 'isbn', '978' || i FROM n;
         INSERT INTO identifiers (book, type, val) VALUES (7, 'ISBN', '9780000000002');",
    );
    let library = CalibreLibrary::open(&source).unwrap();
    let (events, _) = events_of(dir.path(), &library, 7);
    let isbns: Vec<&str> = events
        .iter()
        .filter_map(|event| match event {
            Event::IdentifierSet {
                scheme,
                value: Some(value),
                ..
            } if scheme == "isbn" => Some(value.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(isbns, ["9781635575637"], "the first row of the scheme");
}

#[cfg(unix)]
#[test]
fn one_file_is_copied_under_one_format_and_zeros_are_no_book() {
    let (dir, source) = library_with(
        "INSERT INTO data (book, format, uncompressed_size, name) VALUES
             (1, 'PDF', 1, 'Dune - Frank Herbert'),
             (1, 'MOBI', 1, 'Dune - Frank Herbert'),
             (1, 'CBZ', 1, 'Dune - Frank Herbert'),
             (1, 'OEB', 1, 'Dune - Frank Herbert');",
    );
    let before = CalibreLibrary::open(&source).unwrap();
    let dune = before
        .books()
        .iter()
        .position(|b| b.id == BookId(1))
        .unwrap();
    let epub_only = before.books()[dune].bytes;
    let folder = source.join("Frank Herbert/Dune (1)");
    // A file of zeros with a hole: it takes no room on the disk.
    let zeros = std::fs::File::create(folder.join("Dune - Frank Herbert.pdf")).unwrap();
    zeros.set_len(1024 * 1024).unwrap();
    drop(zeros);
    for extension in ["mobi", "cbz"] {
        std::os::unix::fs::symlink(
            "Dune - Frank Herbert.pdf",
            folder.join(format!("Dune - Frank Herbert.{extension}")),
        )
        .unwrap();
    }
    // A link to the EPUB is the EPUB, not a second book under another format.
    std::os::unix::fs::symlink(
        "Dune - Frank Herbert.epub",
        folder.join("Dune - Frank Herbert.oeb"),
    )
    .unwrap();

    let library = CalibreLibrary::open(&source).unwrap();
    assert!(
        library.books()[dune].bytes <= epub_only + 1024 * 1024,
        "the scan counts each file once"
    );
    let (events, warnings) = events_of(dir.path(), &library, 1);
    assert_eq!(formats(&events), [Format::Epub]);
    assert!(
        warnings
            .iter()
            .any(|w| w.contains("Dune - Frank Herbert.pdf is not a PDF book")),
        "{warnings:?}"
    );
    let repeated = warnings
        .iter()
        .filter(|w| w.contains("is the same file as another format"))
        .count();
    assert_eq!(repeated, 3, "{warnings:?}");
}
