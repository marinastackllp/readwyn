use super::*;

use ryn_fixtures::calibre;

fn real(dir: &Path) -> PathBuf {
    std::fs::canonicalize(dir).unwrap()
}

#[test]
fn fix_a_regular_file_inside_the_library_is_a_file() {
    let dir = tempfile::tempdir().unwrap();
    let root = real(dir.path());
    std::fs::create_dir_all(root.join("Author/Book (1)")).unwrap();
    std::fs::write(root.join("Author/Book (1)/Book.epub"), b"epub").unwrap();
    assert_eq!(
        library_file(&root, &root.join("Author/Book (1)/Book.epub")),
        LibraryFile::File {
            path: root.join("Author/Book (1)/Book.epub"),
            size: 4
        }
    );
    assert!(matches!(
        library_file(&root, &root.join("Author/Book (1)/../Book (1)/Book.epub")),
        LibraryFile::File { .. }
    ));
}

#[test]
fn fix_a_path_out_of_the_library_is_outside() {
    let dir = tempfile::tempdir().unwrap();
    let base = real(dir.path());
    let root = base.join("lib");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::create_dir_all(base.join("lib-other")).unwrap();
    std::fs::write(base.join("secret.epub"), b"secret").unwrap();
    std::fs::write(base.join("lib-other/book.epub"), b"other").unwrap();
    assert_eq!(
        library_file(&root, &root.join("../secret.epub")),
        LibraryFile::Outside
    );
    // An absolute `books.path`: the join replaces the library folder.
    assert_eq!(
        library_file(&root, &root.join(base.join("secret.epub"))),
        LibraryFile::Outside
    );
    // A folder whose name starts with the name of the library folder is another folder.
    assert_eq!(
        library_file(&root, &root.join("../lib-other/book.epub")),
        LibraryFile::Outside
    );
    assert_eq!(
        library_file(&root, &root.join("none.epub")),
        LibraryFile::Missing
    );
    assert_eq!(library_file(&root, &root), LibraryFile::NotAFile);
}

#[cfg(unix)]
#[test]
fn fix_a_symbolic_link_counts_where_it_leads() {
    let dir = tempfile::tempdir().unwrap();
    let base = real(dir.path());
    let root = base.join("lib");
    std::fs::create_dir_all(root.join("Book")).unwrap();
    std::fs::write(base.join("id_rsa"), b"key").unwrap();
    std::fs::write(root.join("Book/real.epub"), b"epub").unwrap();
    std::os::unix::fs::symlink(base.join("id_rsa"), root.join("Book/out.epub")).unwrap();
    std::os::unix::fs::symlink(root.join("Book/real.epub"), root.join("Book/in.epub")).unwrap();
    std::os::unix::fs::symlink(&base, root.join("Up")).unwrap();
    std::os::unix::fs::symlink("/dev/zero", root.join("Book/cover.jpg")).unwrap();
    assert_eq!(
        library_file(&root, &root.join("Book/out.epub")),
        LibraryFile::Outside
    );
    assert_eq!(
        library_file(&root, &root.join("Up/id_rsa")),
        LibraryFile::Outside
    );
    assert_eq!(
        library_file(&root, &root.join("Book/cover.jpg")),
        LibraryFile::Outside
    );
    assert_eq!(
        library_file(&root, &root.join("Book/in.epub")),
        LibraryFile::File {
            path: root.join("Book/real.epub"),
            size: 4
        }
    );
}

#[test]
fn fix_a_cover_over_the_cap_is_skipped_with_a_warning() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("Calibre Library");
    calibre::write_standard_library(&source);
    let cover = source.join("Frank Herbert/Dune (1)/cover.jpg");
    // The JPEG start stays, and a hole follows: the file takes no room on disk.
    let file = std::fs::OpenOptions::new()
        .write(true)
        .open(&cover)
        .unwrap();
    file.set_len(MAX_COVER_BYTES + 1).unwrap();
    drop(file);

    let library = CalibreLibrary::open(&source).unwrap();
    let dune = library
        .books()
        .iter()
        .position(|b| b.id == BookId(1))
        .unwrap();
    assert!(
        library.books()[dune].bytes < MAX_COVER_BYTES,
        "the scan counts the cover that the import skips"
    );
    let blobs = BlobStore::new(dir.path().join("blobs"));
    let mut warnings = Vec::new();
    let events = library
        .book_events(dune, &blobs, Timestamp(0), &mut warnings)
        .unwrap();
    assert!(
        !events.iter().any(|e| matches!(e, Event::CoverSet { .. })),
        "the import copied a cover over the cap"
    );
    assert!(
        warnings
            .iter()
            .any(|w| w.contains("cover.jpg is larger than 64 MB")),
        "{warnings:?}"
    );
}

#[test]
fn fix_a_value_over_the_limit_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("lib");
    std::fs::create_dir_all(&source).unwrap();
    let db = source.join("metadata.db");
    Connection::open(&db)
        .unwrap()
        .execute_batch("CREATE TABLE books (id INTEGER PRIMARY KEY, title TEXT);")
        .unwrap();
    // An expression makes a value of 80 MB from a file of a few kB. The importer reads no
    // generated column (`lib_generated_columns_tests.rs`), so the check runs the
    // expression on the connection of the importer.
    let (conn, _) = open_read_only(&db).unwrap();
    let result: rusqlite::Result<i64> =
        conn.query_row("SELECT length(printf('%.*c', 80000000, 'x'))", [], |row| {
            row.get(0)
        });
    assert!(
        result.is_err(),
        "a value over {MAX_VALUE_BYTES} bytes was read: {result:?}"
    );
}

#[test]
fn fix_a_view_in_place_of_a_table_is_read_as_a_missing_table() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("Calibre Library");
    calibre::write_standard_library(&source);
    {
        let conn = Connection::open(source.join("metadata.db")).unwrap();
        conn.execute_batch(
            "ALTER TABLE tags RENAME TO tags_table;
             CREATE VIEW tags AS SELECT * FROM tags_table;",
        )
        .unwrap();
    }
    // The query on the view fails: the scan reads no view, and the books have no tags.
    let library = CalibreLibrary::open(&source).unwrap();
    assert_eq!(library.warnings().len(), 1, "{:?}", library.warnings());
    assert!(library.warnings()[0].contains("books_tags_link"));
    let blobs = BlobStore::new(dir.path().join("blobs"));
    let mut warnings = Vec::new();
    let events = library
        .book_events(0, &blobs, Timestamp(0), &mut warnings)
        .unwrap();
    assert!(
        !events.iter().any(|e| matches!(e, Event::TagsSet { .. })),
        "the import read a view"
    );
}

#[test]
fn fix_a_text_budget_refuses_more_than_its_limit() {
    let mut budget = MemoryBudget::new(10, "one book");
    budget.take(6).unwrap();
    budget.take(4).unwrap();
    assert!(matches!(
        budget.take(1),
        Err(ImportError::TooLarge("one book", 0))
    ));
    let mut budget = MemoryBudget::new(MAX_BOOK_BYTES, "one book");
    assert!(matches!(
        budget.take(usize::MAX),
        Err(ImportError::TooLarge("one book", 256))
    ));
}

#[test]
fn fix_an_empty_item_still_costs_memory() {
    let mut budget = MemoryBudget::new(MAX_BOOK_BYTES, "one book");
    budget.item(0, 0, string_cost("")).unwrap();
    assert!(budget.left < MAX_BOOK_BYTES, "an empty text cost nothing");
    let before = budget.left;
    budget
        .item(
            std::mem::size_of::<(Column, Value)>(),
            0,
            value_cost(&Value::Text(String::new())),
        )
        .unwrap();
    assert!(budget.left < before, "an empty custom value cost nothing");
}

/// A `tags` table without a primary key: many rows with the same ID and an empty name, and
/// many links of book 1 to that ID. The join gives links times tags rows.
fn duplicate_tags(links: usize, tags: usize) -> Connection {
    let conn = Connection::open_in_memory().unwrap();
    conn.execute_batch(
        "CREATE TABLE tags (id INTEGER, name TEXT);
         CREATE TABLE books_tags_link (id INTEGER PRIMARY KEY, book INTEGER, tag INTEGER);",
    )
    .unwrap();
    for _ in 0..tags {
        conn.execute("INSERT INTO tags (id, name) VALUES (1, '')", [])
            .unwrap();
    }
    for _ in 0..links {
        conn.execute("INSERT INTO books_tags_link (book, tag) VALUES (1, 1)", [])
            .unwrap();
    }
    conn
}

/// The tags of each book of `duplicate_tags`, read as the scan reads them.
fn scanned_tags(
    conn: &Connection,
    budget: &mut MemoryBudget,
) -> Result<Lists<String>, ImportError> {
    let known = HashSet::from([1]);
    let mut warnings = Vec::new();
    Scan::new(conn, &known, budget, &mut warnings).rows(
        "SELECT l.book, l.id, t.name FROM books_tags_link l JOIN tags t ON t.id = l.tag",
        ordered_name,
        true,
    )
}

#[test]
fn fix_a_join_of_empty_names_runs_out_of_the_budget() {
    let conn = duplicate_tags(100, 100);
    // 10,000 rows cost at least 10,000 times `ALLOCATION_BYTES`, also when the scan keeps
    // each name of a book once.
    let mut budget = MemoryBudget::new(100_000, "the books");
    let result = scanned_tags(&conn, &mut budget);
    assert!(
        matches!(result, Err(ImportError::TooLarge(_, _))),
        "a join of empty names ran without a limit: {:?}",
        result.as_ref().map(HashMap::len)
    );
    // A book keeps each tag once.
    let conn = duplicate_tags(5, 1);
    let mut budget = MemoryBudget::new(MAX_SCAN_BYTES, "the books");
    let tags = scanned_tags(&conn, &mut budget).unwrap();
    assert_eq!(tags.get(&1).map(Vec::len), Some(1));
}

#[test]
fn fix_a_join_of_empty_custom_values_runs_out_of_the_budget() {
    let conn = Connection::open_in_memory().unwrap();
    conn.execute_batch(
        "CREATE TABLE custom_column_1 (id INTEGER, value TEXT);
         CREATE TABLE books_custom_column_1_link (id INTEGER PRIMARY KEY, book INTEGER,
             value INTEGER, extra REAL);",
    )
    .unwrap();
    for _ in 0..100 {
        conn.execute("INSERT INTO custom_column_1 (id, value) VALUES (1, '')", [])
            .unwrap();
        conn.execute(
            "INSERT INTO books_custom_column_1_link (book, value) VALUES (1, 1)",
            [],
        )
        .unwrap();
    }
    let columns = vec![Column {
        id: 1,
        label: "shelf".into(),
        datatype: "text".into(),
        normalized: true,
        multiple: true,
    }];
    // 10,000 empty values cost at least 10,000 times the record of a `Value`.
    let mut budget = MemoryBudget::new(100_000, "the books");
    let known = HashSet::from([1]);
    let mut warnings = Vec::new();
    let result = custom_values(&conn, &columns, &known, &mut budget, &mut warnings);
    assert!(
        matches!(result, Err(ImportError::TooLarge("the books", _))),
        "a join of empty custom values grew a map without a limit: {:?}",
        result.as_ref().map(HashMap::len)
    );
}
