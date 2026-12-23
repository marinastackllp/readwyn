use super::*;

use std::cell::Cell;

use ryn_fixtures::calibre;

fn library_with(sql: &str) -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("Calibre Library");
    calibre::write_standard_library(&source);
    let conn = Connection::open(source.join("metadata.db")).unwrap();
    conn.execute_batch(sql).unwrap();
    (dir, source)
}

fn events_of(dir: &Path, library: &CalibreLibrary, id: i64) -> (Vec<Event>, Vec<String>) {
    let index = library.rows.iter().position(|row| row.id == id).unwrap();
    let blobs = BlobStore::new(dir.join("blobs"));
    let mut warnings = Vec::new();
    let events = library
        .book_events(index, &blobs, Timestamp(0), &mut warnings)
        .unwrap();
    (events, warnings)
}

fn computed_warnings(library: &CalibreLibrary, table: &str, column: &str) -> usize {
    library
        .warnings()
        .iter()
        .filter(|w| w.contains(&format!("column {column} of the table {table}")))
        .count()
}

#[test]
fn a_title_that_the_database_computes_is_not_read() {
    let (dir, source) = library_with(
        "ALTER TABLE books DROP COLUMN title;
         ALTER TABLE books ADD COLUMN title TEXT
           GENERATED ALWAYS AS ('computed ' || id) VIRTUAL;",
    );
    let library = CalibreLibrary::open(&source).unwrap();
    for book in library.books() {
        assert!(
            !book.title.contains("computed"),
            "the scan read a generated title: {}",
            book.title
        );
    }
    assert_eq!(
        computed_warnings(&library, "books", "title"),
        1,
        "{:?}",
        library.warnings()
    );
    let (events, _) = events_of(dir.path(), &library, 1);
    assert!(matches!(
        &events[0],
        Event::BookAdded { title, authors, .. }
            if !title.contains("computed") && authors == &["Frank Herbert"]
    ));
    assert!(events.iter().any(|e| matches!(e, Event::TagsSet { .. })));
}

#[test]
fn a_description_that_the_database_computes_is_not_read() {
    let (dir, source) = library_with(
        "DROP TABLE comments;
         CREATE TABLE comments (id INTEGER PRIMARY KEY, book INTEGER NOT NULL,
           text TEXT GENERATED ALWAYS AS ('computed ' || book) VIRTUAL, UNIQUE(book));
         INSERT INTO comments (book) SELECT id FROM books;",
    );
    let library = CalibreLibrary::open(&source).unwrap();
    assert_eq!(
        computed_warnings(&library, "comments", "text"),
        1,
        "{:?}",
        library.warnings()
    );
    let (events, _) = events_of(dir.path(), &library, 1);
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, Event::DescriptionSet { .. })),
        "the import read a generated description"
    );
    assert!(matches!(
        &events[0],
        Event::BookAdded { title, .. } if title == "Dune"
    ));
}

#[test]
fn a_stored_generated_column_is_not_read_either() {
    let (dir, source) = library_with(
        "ALTER TABLE tags RENAME TO tags_old;
         CREATE TABLE tags (id INTEGER PRIMARY KEY,
           name TEXT GENERATED ALWAYS AS ('computed ' || id) STORED,
           link TEXT NOT NULL DEFAULT '');
         INSERT INTO tags (id, link) SELECT id, link FROM tags_old;
         DROP TABLE tags_old;",
    );
    let library = CalibreLibrary::open(&source).unwrap();
    assert_eq!(
        computed_warnings(&library, "tags", "name"),
        1,
        "{:?}",
        library.warnings()
    );
    let (events, _) = events_of(dir.path(), &library, 1);
    assert!(
        !events.iter().any(|e| matches!(e, Event::TagsSet { .. })),
        "the import read a generated tag"
    );
}

#[test]
fn a_library_without_generated_columns_gives_no_warning_of_them() {
    let (_dir, source) = library_with("SELECT 1;");
    let library = CalibreLibrary::open(&source).unwrap();
    assert!(
        !library.warnings().iter().any(|w| w.contains("computes")),
        "{:?}",
        library.warnings()
    );
}

#[test]
fn the_rule_reads_a_generated_column_as_null_and_denies_a_table_it_could_not_check() {
    let rule = ReadRule {
        generated: HashSet::from([("books".to_owned(), "title".to_owned())]),
        unchecked: HashSet::from(["odd".to_owned()]),
        left_out: LeftOut::default(),
    };
    let read = |table, column| {
        rule.authorize(&AuthAction::Read {
            table_name: table,
            column_name: column,
        })
    };
    assert_eq!(read("Books", "TITLE"), Authorization::Ignore);
    assert_eq!(read("books", "path"), Authorization::Allow);
    assert_eq!(read("ODD", "x"), Authorization::Deny);
    assert_eq!(rule.authorize(&AuthAction::Select), Authorization::Allow);
    let left_out: Vec<(String, String)> = rule.left_out.lock().unwrap().iter().cloned().collect();
    assert_eq!(left_out, vec![("books".to_owned(), "title".to_owned())]);
    assert_eq!(left_out_warnings(&rule.left_out).len(), 1);
}

thread_local! {
    static PANICKED: Cell<bool> = const { Cell::new(false) };
}

/// A library can catch the panic, so only a hook sees it.
fn record_panics() {
    static HOOK: std::sync::Once = std::sync::Once::new();
    HOOK.call_once(|| {
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            PANICKED.with(|panicked| panicked.set(true));
            previous(info);
        }));
    });
}

#[test]
fn a_key_column_whose_name_is_not_utf8_gives_no_panic() {
    record_panics();
    // With one test thread, an earlier test can have panicked on this thread.
    PANICKED.with(|panicked| panicked.set(false));
    let mut create = b"CREATE TABLE comments (\"".to_vec();
    create.push(0xFF);
    create.extend_from_slice(
        b"\" INTEGER PRIMARY KEY, book INTEGER NOT NULL, text TEXT NOT NULL COLLATE NOCASE, \
          UNIQUE(book))",
    );
    let hex: String = create.iter().map(|b| format!("{b:02X}")).collect();
    let (dir, source) = library_with(&format!(
        "PRAGMA writable_schema = ON;
         UPDATE sqlite_master SET sql = CAST(X'{hex}' AS TEXT)
           WHERE type = 'table' AND name = 'comments';
         PRAGMA writable_schema = OFF;"
    ));
    let library = CalibreLibrary::open(&source).unwrap();
    let (events, _) = events_of(dir.path(), &library, 1);
    assert!(
        !PANICKED.with(Cell::get),
        "a name that is not UTF-8 reached the authorizer"
    );
    assert!(matches!(
        &events[0],
        Event::BookAdded { title, .. } if title == "Dune"
    ));
}
