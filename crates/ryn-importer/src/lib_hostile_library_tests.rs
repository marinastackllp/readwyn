//! A calibre library from outside (`docs/security.md`): a table that cannot be read, a
//! value of another type, a text that is not UTF-8, a long name, a table without its
//! index, an ID or a number out of range, and a name of a file with a separator. Each
//! library imports, with a warning where a part of it is lost.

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

fn title_of(events: &[Event]) -> &str {
    match &events[0] {
        Event::BookAdded { title, .. } => title,
        other => panic!("the first record is not BookAdded: {other:?}"),
    }
}

fn authors_of(events: &[Event]) -> &[String] {
    match &events[0] {
        Event::BookAdded { authors, .. } => authors,
        other => panic!("the first record is not BookAdded: {other:?}"),
    }
}

#[test]
fn views_in_place_of_link_tables_are_missing_tables_with_a_warning() {
    let (dir, source) = library_with(
        "DROP TABLE books_ratings_link;
         CREATE VIEW books_ratings_link AS WITH RECURSIVE r(id, book, rating) AS
           (SELECT 1, 1, 1 UNION ALL SELECT id + 1, book, rating FROM r)
           SELECT id, book, rating FROM r;
         DROP TABLE books_publishers_link;
         CREATE VIEW books_publishers_link AS SELECT b.id AS id, b.id AS book, 1 AS publisher
           FROM books b;",
    );
    let library = CalibreLibrary::open(&source).unwrap();
    let warnings = library.warnings().join("\n");
    assert!(warnings.contains("books_ratings_link"), "{warnings}");
    assert!(warnings.contains("books_publishers_link"), "{warnings}");
    let (events, _) = events_of(dir.path(), &library, 1);
    assert_eq!(title_of(&events), "Dune");
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, Event::RatingSet { .. } | Event::PublisherSet { .. }))
    );
    // The other tables stay.
    assert!(events.iter().any(|e| matches!(e, Event::TagsSet { .. })));
}

#[test]
fn custom_columns_without_their_tables_are_skipped_with_a_warning() {
    let (dir, source) = library_with(
        "INSERT INTO custom_columns (id, label, name, datatype, is_multiple, normalized)
           VALUES (10, 'lost_int', 'Lost', 'int', 0, 0),
                  (11, 'lost_tags', 'Lost tags', 'text', 1, 1),
                  (12, 'lost_series', 'Lost series', 'series', 0, 1);
         CREATE TABLE custom_column_12 (id INTEGER PRIMARY KEY AUTOINCREMENT, value TEXT NOT NULL,
           link TEXT NOT NULL DEFAULT '', UNIQUE(value));
         INSERT INTO custom_column_12 (value) VALUES ('Orphan');",
    );
    let library = CalibreLibrary::open(&source).unwrap();
    let warnings = library.warnings().join("\n");
    for label in ["lost_int", "lost_tags", "lost_series"] {
        assert!(warnings.contains(label), "{warnings}");
    }
    let (events, _) = events_of(dir.path(), &library, 1);
    // The other columns stay: the page count of Dune.
    assert!(events.iter().any(|e| matches!(
        e,
        Event::PageCountSet {
            pages: Some(412),
            ..
        }
    )));
}

#[test]
fn custom_columns_with_ids_at_the_edges_are_read() {
    let (dir, source) = library_with(
        r#"INSERT INTO custom_columns (id, label, name, datatype, is_multiple, normalized)
             VALUES (-1, 'minus', 'Minus', 'int', 0, 0), (0, 'zero', 'Zero', 'int', 0, 0),
                    (13, 'odd_flags', 'Odd flags', 'text', -1, 2);
           CREATE TABLE "custom_column_-1" (id INTEGER PRIMARY KEY AUTOINCREMENT, book INTEGER,
             value INTEGER, UNIQUE(book));
           INSERT INTO "custom_column_-1" (book, value) VALUES (1, 7);
           CREATE TABLE custom_column_0 (id INTEGER PRIMARY KEY AUTOINCREMENT, book INTEGER,
             value INTEGER, UNIQUE(book));
           INSERT INTO custom_column_0 (book, value) VALUES (1, 8);
           CREATE TABLE custom_column_13 (id INTEGER PRIMARY KEY AUTOINCREMENT,
             value TEXT NOT NULL, link TEXT NOT NULL DEFAULT '', UNIQUE(value));
           CREATE TABLE books_custom_column_13_link (id INTEGER PRIMARY KEY,
             book INTEGER NOT NULL, value INTEGER NOT NULL, extra REAL, UNIQUE(book, value));
           INSERT INTO custom_column_13 (value) VALUES ('flag');
           INSERT INTO books_custom_column_13_link (book, value) VALUES (1, 1);"#,
    );
    let library = CalibreLibrary::open(&source).unwrap();
    assert!(library.warnings().is_empty(), "{:?}", library.warnings());
    let (events, _) = events_of(dir.path(), &library, 1);
    let extra = |key: &str| {
        events.iter().find_map(|e| match e {
            Event::ExtraSet {
                key: k,
                value: Some(v),
                ..
            } if k == key => Some(v.clone()),
            _ => None,
        })
    };
    assert_eq!(extra("#minus").as_deref(), Some("7"));
    assert_eq!(extra("#zero").as_deref(), Some("8"));
    // `is_multiple` -1 is true: the value is a list.
    assert_eq!(extra("#odd_flags").as_deref(), Some("flag"));
}

#[test]
fn values_of_another_type_are_converted_or_missing() {
    let (dir, source) = library_with(
        "UPDATE books SET has_cover = 'yes' WHERE id = 3;
         UPDATE books SET title = X'5069726100ff6e657369' WHERE id = 7;
         UPDATE books SET series_index = 'three' WHERE id = 2;
         UPDATE books SET timestamp = 1700000000, last_modified = 3.5 WHERE id = 4;
         UPDATE authors SET name = X'556e6b6e6f776e' WHERE name = 'Unknown';
         UPDATE data SET format = X'45505542' WHERE book = 10;",
    );
    let library = CalibreLibrary::open(&source).unwrap();
    assert_eq!(library.books().len(), 8);
    let (piranesi, _) = events_of(dir.path(), &library, 7);
    // The blob is the text with its NUL removed and its bad byte replaced.
    assert_eq!(title_of(&piranesi), "Pira\u{FFFD}nesi");
    let (children, _) = events_of(dir.path(), &library, 2);
    assert!(children.iter().any(|e| matches!(
        e,
        Event::SeriesSet {
            series: Some(SeriesRef { index, .. }),
            ..
        } if (*index - 1.0).abs() < f64::EPSILON
    )));
    let (notes, _) = events_of(dir.path(), &library, 12);
    assert_eq!(authors_of(&notes), ["Unknown"]);
    let (ponniyin, _) = events_of(dir.path(), &library, 10);
    assert!(ponniyin.iter().any(|e| matches!(
        e,
        Event::FormatAdded {
            format: Format::Epub,
            ..
        }
    )));
    let (emma, warnings) = events_of(dir.path(), &library, 3);
    assert!(!emma.iter().any(|e| matches!(e, Event::CoverSet { .. })));
    assert!(warnings.is_empty(), "{warnings:?}");
}

#[test]
fn texts_that_are_not_utf8_read_with_each_bad_byte_replaced() {
    let (dir, source) = library_with(
        "INSERT INTO tags (name) VALUES (CAST(X'5370696365C328C0AFEDA080' AS TEXT));
         INSERT INTO books_tags_link (book, tag) SELECT 1, max(id) FROM tags;
         INSERT INTO publishers (name) VALUES (CAST(X'486967686275727920E282' AS TEXT));
         INSERT INTO books_publishers_link (book, publisher) SELECT 3, max(id) FROM publishers;
         INSERT INTO custom_column_6 (value) VALUES (CAST(X'6F776E6564FFFE' AS TEXT));
         INSERT INTO books_custom_column_6_link (book, value) SELECT 3, max(id) FROM custom_column_6;",
    );
    let library = CalibreLibrary::open(&source).unwrap();
    let (dune, _) = events_of(dir.path(), &library, 1);
    assert!(dune.iter().any(|e| matches!(
        e,
        Event::TagsSet { tags, .. } if tags.iter().any(|t| t.starts_with("Spice\u{FFFD}("))
    )));
    let (emma, _) = events_of(dir.path(), &library, 3);
    assert!(emma.iter().any(|e| matches!(
        e,
        Event::PublisherSet { publisher: Some(p), .. } if p == "Highbury \u{FFFD}"
    )));
    assert!(emma.iter().any(|e| matches!(
        e,
        Event::ShelfAdded { shelf, .. } if shelf.starts_with("owned\u{FFFD}")
    )));
}

#[test]
fn a_long_title_and_a_long_author_are_cut_when_the_scan_reads_them() {
    // Each name is longer than `MAX_NAME_BYTES`. A generated column is not read
    // (`lib_generated_columns_tests.rs`), so the long names are stored values.
    let (dir, source) = library_with(&format!(
        "UPDATE books SET title = hex(zeroblob({half}));
         UPDATE authors SET name = hex(zeroblob({half})) || id;",
        half = MAX_NAME_BYTES / 2 + 1
    ));
    let library = CalibreLibrary::open(&source).unwrap();
    for book in library.books() {
        assert!(book.title.len() <= MAX_NAME_BYTES + '…'.len_utf8());
        assert!(book.title.ends_with('…'));
    }
    let (events, _) = events_of(dir.path(), &library, 1);
    assert!(title_of(&events).len() <= MAX_NAME_BYTES + '…'.len_utf8());
    for author in authors_of(&events) {
        assert!(
            author.len() <= MAX_NAME_BYTES + '…'.len_utf8(),
            "{}",
            author.len()
        );
    }
}

#[test]
fn a_link_table_is_read_once_and_its_rows_of_other_books_are_dropped() {
    // The links of a book that does not exist come first; the table has no index.
    let (dir, source) = library_with(
        "ALTER TABLE books_languages_link RENAME TO languages_link_old;
         CREATE TABLE books_languages_link (id INTEGER PRIMARY KEY, book INTEGER NOT NULL,
           lang_code INTEGER NOT NULL, item_order INTEGER NOT NULL DEFAULT 0);
         WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 10000)
           INSERT INTO books_languages_link (book, lang_code, item_order)
           SELECT 999999999, 1, i FROM n;
         INSERT INTO books_languages_link (book, lang_code, item_order)
           SELECT book, lang_code, item_order FROM languages_link_old;
         DROP TABLE languages_link_old;",
    );
    let library = CalibreLibrary::open(&source).unwrap();
    assert!(library.warnings().is_empty(), "{:?}", library.warnings());
    assert!(!library.links.languages.contains_key(&999_999_999));
    let (aram, _) = events_of(dir.path(), &library, 9);
    assert!(aram.iter().any(|e| matches!(
        e,
        Event::LanguagesSet { languages, .. } if languages == &["tam"]
    )));
}

#[test]
fn a_join_that_repeats_each_author_gives_each_author_once() {
    let (dir, source) = library_with(
        "ALTER TABLE authors RENAME TO authors_old;
         CREATE TABLE authors (id INTEGER, name TEXT NOT NULL, sort TEXT,
           link TEXT NOT NULL DEFAULT '');
         WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 30)
           INSERT INTO authors (id, name, sort, link)
           SELECT a.id, a.name, a.sort, a.link FROM authors_old a, n;
         DROP TABLE authors_old;
         ALTER TABLE books_authors_link RENAME TO authors_link_old;
         CREATE TABLE books_authors_link (id INTEGER PRIMARY KEY, book INTEGER NOT NULL,
           author INTEGER NOT NULL);
         WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 30)
           INSERT INTO books_authors_link (book, author)
           SELECT l.book, l.author FROM authors_link_old l, n;
         DROP TABLE authors_link_old;",
    );
    let library = CalibreLibrary::open(&source).unwrap();
    let (dune, _) = events_of(dir.path(), &library, 1);
    assert_eq!(authors_of(&dune), ["Frank Herbert"]);
}

#[test]
fn a_review_over_the_limit_is_skipped_with_a_warning() {
    let (dir, source) = library_with(&format!(
        "UPDATE custom_column_5 SET value = '<p>' || hex(zeroblob({})) || '</p>' WHERE book = 1",
        ryn_api::MAX_REVIEW / 2 + 1
    ));
    let library = CalibreLibrary::open(&source).unwrap();
    let (dune, warnings) = events_of(dir.path(), &library, 1);
    assert!(!dune.iter().any(|e| matches!(e, Event::ReviewSet { .. })));
    assert!(!dune.iter().any(|e| matches!(
        e,
        Event::ExtraSet { key, .. } if key == "#goodreads_review"
    )));
    assert!(
        warnings.iter().any(|w| w.contains("review")),
        "{warnings:?}"
    );
}

#[test]
fn a_review_loses_the_code_of_its_script_and_style_elements() {
    assert_eq!(
        html_to_text(
            "<p>A classic.</p><script type=\"text/javascript\">window.location = \"x\";</script><style>body { display: none }</style>"
        ),
        "A classic."
    );
}

#[test]
fn a_book_id_out_of_range_gets_a_free_id_with_a_warning() {
    let insert = |id: &str, title: &str| {
        format!(
            "INSERT INTO books (id, title, sort, timestamp, pubdate, path, uuid, has_cover,
               last_modified) VALUES ({id}, '{title}', '{title}', '2023-03-01 10:00:00+00:00',
               '0101-01-01 00:00:00+00:00', 'Edge/{title}', NULL, 0,
               '2023-03-01 10:00:00+00:00');"
        )
    };
    let (_dir, source) = library_with(
        &[
            insert("0", "Zero"),
            insert("-1", "Minus"),
            insert("1099511627776", "Last"),
            insert("9223372036854775807", "Largest"),
        ]
        .concat(),
    );
    let library = CalibreLibrary::open(&source).unwrap();
    let id_of = |title: &str| {
        library
            .books()
            .iter()
            .find(|b| b.title == title)
            .map(|b| b.id)
            .unwrap()
    };
    // The highest kept ID is 12, the ID of Untitled Notes.
    let mut new: Vec<u64> = ["Zero", "Minus", "Last", "Largest"]
        .iter()
        .map(|title| id_of(title).0)
        .collect();
    new.sort();
    assert_eq!(new, [13, 14, 15, 16]);
    assert_eq!(id_of("Dune"), BookId(1));
    assert_eq!(library.warnings().len(), 4, "{:?}", library.warnings());
}

#[test]
fn a_page_count_out_of_the_range_of_its_field_is_no_page_count() {
    let (dir, source) = library_with(
        "UPDATE custom_column_7 SET value = 4294967297 WHERE book = 1;
         INSERT INTO custom_column_8 (book, value) VALUES (2, -1);",
    );
    let library = CalibreLibrary::open(&source).unwrap();
    let (dune, _) = events_of(dir.path(), &library, 1);
    assert!(!dune.iter().any(|e| matches!(e, Event::PageCountSet { .. })));
    let (children, _) = events_of(dir.path(), &library, 2);
    assert!(
        !children
            .iter()
            .any(|e| matches!(e, Event::WordCountSet { .. }))
    );
}

#[test]
fn a_file_name_with_a_separator_names_no_file() {
    assert!(one_file_name("Dune - Frank Herbert.epub"));
    assert!(one_file_name("..epub"));
    assert!(!one_file_name(
        "../../Frank Herbert/Dune (1)/Dune - Frank Herbert.epub"
    ));
    assert!(!one_file_name("/proc/self/environ.mobi"));
    assert!(!one_file_name("a\\b.epub"));
    assert!(!one_file_name(".."));
    assert!(!one_file_name(""));

    let (dir, source) = library_with(
        "UPDATE data SET name = '../../Frank Herbert/Dune (1)/Dune - Frank Herbert' WHERE book = 12;",
    );
    let library = CalibreLibrary::open(&source).unwrap();
    let notes = library.books().iter().find(|b| b.id == BookId(12)).unwrap();
    assert!(notes.formats.is_empty());
    let (events, warnings) = events_of(dir.path(), &library, 12);
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, Event::FormatAdded { .. }))
    );
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(warnings[0].contains("is missing"), "{warnings:?}");
}

#[test]
fn the_warnings_of_a_book_show_no_hidden_characters() {
    let (dir, source) = library_with(
        "UPDATE books SET title = 'Piranesi ' || char(0x202E) || 'exe.txt' || char(0x202C)
           WHERE id = 7;
         INSERT INTO data (book, format, uncompressed_size, name)
           VALUES (7, 'L' || char(0x200B) || 'IT', 1, 'Piranesi');",
    );
    let library = CalibreLibrary::open(&source).unwrap();
    let (_, warnings) = events_of(dir.path(), &library, 7);
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(ryn_parse::clean::is_clean(&warnings[0]), "{warnings:?}");
}
