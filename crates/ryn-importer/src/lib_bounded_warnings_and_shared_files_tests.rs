use super::*;

#[cfg(unix)]
use super::support::scanned;
use super::support::{events_of, formats, library_with};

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
fn a_warning_names_a_title_of_200_characters_whole_and_a_longer_title_cut() {
    let (dir, source) = library_with(
        "UPDATE books SET title = printf('%.*c', 200, 'é') WHERE id = 3;
         UPDATE books SET title = printf('%.*c', 201, 'é') WHERE id = 12;
         INSERT INTO data (book, format, uncompressed_size, name)
             VALUES (3, 'X1', 1, 'Emma'), (12, 'X1', 1, 'Untitled Notes');",
    );
    let library = CalibreLibrary::open(&source).unwrap();
    for (book, cut) in [(3, false), (12, true)] {
        let (_, warnings) = events_of(dir.path(), &library, book);
        assert_eq!(warnings.len(), 1, "{warnings:?}");
        assert_eq!(warnings[0].matches('é').count(), 200, "{warnings:?}");
        assert_eq!(warnings[0].contains("é…"), cut, "{warnings:?}");
    }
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
fn a_file_with_links_to_it_is_counted_and_copied_once() {
    let (dir, source) = library_with(
        "INSERT INTO data (book, format, uncompressed_size, name) VALUES
             (1, 'MOBI', 1, 'Dune - Frank Herbert'),
             (1, 'OEB', 1, 'Dune - Frank Herbert');",
    );
    let epub_only = scanned(&CalibreLibrary::open(&source).unwrap(), 1).bytes;
    let folder = source.join("Frank Herbert/Dune (1)");
    for extension in ["mobi", "oeb"] {
        std::os::unix::fs::symlink(
            "Dune - Frank Herbert.epub",
            folder.join(format!("Dune - Frank Herbert.{extension}")),
        )
        .unwrap();
    }

    let library = CalibreLibrary::open(&source).unwrap();
    assert_eq!(scanned(&library, 1).bytes, epub_only);
    let (events, warnings) = events_of(dir.path(), &library, 1);
    assert_eq!(formats(&events), [Format::Epub]);
    let repeated = warnings
        .iter()
        .filter(|w| w.contains("is the same file as another format"))
        .count();
    assert_eq!((repeated, warnings.len()), (2, 2), "{warnings:?}");
}

#[test]
fn a_file_of_zeros_is_no_book() {
    let (dir, source) = library_with(
        "INSERT INTO data (book, format, uncompressed_size, name)
             VALUES (1, 'PDF', 1, 'Dune - Frank Herbert');",
    );
    let file = source.join("Frank Herbert/Dune (1)/Dune - Frank Herbert.pdf");
    let zeros = std::fs::File::create(file).unwrap();
    zeros.set_len(1024 * 1024).unwrap();
    drop(zeros);
    let library = CalibreLibrary::open(&source).unwrap();
    let (events, warnings) = events_of(dir.path(), &library, 1);
    assert_eq!(formats(&events), [Format::Epub]);
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(
        warnings[0].contains("Dune - Frank Herbert.pdf is not a PDF book"),
        "{warnings:?}"
    );
}
