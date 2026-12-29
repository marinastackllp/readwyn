use super::*;

use super::support::{change, events_of, formats, library, library_with, scanned};

#[cfg(unix)]
#[test]
fn a_metadata_db_that_links_out_of_the_folder_is_no_library() {
    let (dir, source) = library();
    let outside = dir.path().join("elsewhere.db");
    std::fs::rename(source.join("metadata.db"), &outside).unwrap();
    std::os::unix::fs::symlink(&outside, source.join("metadata.db")).unwrap();
    assert!(matches!(
        CalibreLibrary::open(&source),
        Err(ImportError::NotALibrary(_))
    ));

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
    let (dir, source) = library();
    let one = scanned(&CalibreLibrary::open(&source).unwrap(), 3).clone();
    change(
        &source,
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
    assert_eq!(scanned(&library, 3), &one);
    let (events, warnings) = events_of(dir.path(), &library, 3);
    assert_eq!(formats(&events), [Format::Epub]);
    assert!(warnings.is_empty(), "{warnings:?}");
}

#[test]
fn a_book_on_thousands_of_shelves_keeps_its_limit_with_a_warning() {
    // The column 6 of the standard library is `goodreads_shelves`.
    let (dir, source) = library_with(&format!(
        "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < {})
             INSERT INTO custom_column_6 (value) SELECT printf('shelf-%05d', i) FROM n;
         INSERT INTO books_custom_column_6_link (book, value)
             SELECT 2, id FROM custom_column_6 WHERE value LIKE 'shelf-%';",
        MAX_BOOK_SHELVES + 500
    ));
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
    let (dir, source) = library();
    let mut gif = b"GIF89a".to_vec();
    gif.extend_from_slice(b"%PDF-1.4\n1 0 obj << /Type /Catalog >> endobj\n");
    std::fs::write(
        source.join("Ursula K. Le Guin/The Left Hand of Darkness (4)/cover.jpg"),
        &gif,
    )
    .unwrap();
    let mut jpeg = vec![0xFF, 0xD8, 0xFF, 0xE0];
    jpeg.extend_from_slice(b"\x89PNG\r\n\x1a\n not the rest of a JPEG");
    std::fs::write(source.join("Frank Herbert/Dune (1)/cover.jpg"), &jpeg).unwrap();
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
    let (events, _) = events_of(dir.path(), &library, 7);
    assert!(
        events
            .iter()
            .any(|event| matches!(event, Event::CoverSet { .. }))
    );
}
