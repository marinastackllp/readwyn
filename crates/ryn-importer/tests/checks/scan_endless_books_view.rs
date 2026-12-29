use std::time::Duration;

use ryn_importer::{CalibreLibrary, ImportError};

#[test]
fn sec_scan_of_endless_books_view_returns() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().to_owned();
    // The filter lets no row through, so the query uses no growing memory and only runs for ever.
    ryn_fixtures::sqlite::execute(
        &source.join("metadata.db"),
        "CREATE TABLE data (id INTEGER PRIMARY KEY, book INTEGER, format TEXT, name TEXT);
         CREATE VIEW books AS
           WITH RECURSIVE c(x) AS (SELECT 1 UNION ALL SELECT x + 1 FROM c)
           SELECT x AS id, 't' AS title, NULL AS timestamp, NULL AS pubdate,
                  1.0 AS series_index, '' AS path, 0 AS has_cover,
                  NULL AS last_modified, NULL AS uuid
           FROM c WHERE x < 0;",
    );
    let opened = ryn_test_rules::cpu::within(
        Duration::from_secs(1),
        "the scan of a library whose list of books is an endless view",
        move || CalibreLibrary::open(&source).map(|library| library.books().len()),
    );
    assert!(
        matches!(opened, Err(ImportError::Database(_))),
        "{opened:?}"
    );
}
