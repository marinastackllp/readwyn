//! A crafted `metadata.db` must not hang the scan. In this database,
//! `books` is a view over an endless recursive query that yields no row. The scan
//! (`CalibreLibrary::open`) must return, with an error or with a result, in bounded
//! time.

use std::fs;
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;

use ryn_importer::CalibreLibrary;

fn scratch(test: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!(
        "ryn-importer-{test}-{}-{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn sec_scan_of_endless_books_view_returns() {
    let dir = scratch("sec_s00_2");
    let source = dir.join("Calibre Library");
    fs::create_dir_all(&source).unwrap();
    {
        let conn = rusqlite::Connection::open(source.join("metadata.db")).unwrap();
        // The recursive query never ends, and its filter lets no row through, so the
        // query uses no growing memory: it only runs for ever.
        conn.execute_batch(
            "CREATE TABLE data (id INTEGER PRIMARY KEY, book INTEGER, format TEXT, name TEXT);
             CREATE VIEW books AS
               WITH RECURSIVE c(x) AS (SELECT 1 UNION ALL SELECT x + 1 FROM c)
               SELECT x AS id, 't' AS title, NULL AS timestamp, NULL AS pubdate,
                      1.0 AS series_index, '' AS path, 0 AS has_cover,
                      NULL AS last_modified, NULL AS uuid
               FROM c WHERE x < 0;",
        )
        .unwrap();
    }

    let (tx, rx) = mpsc::channel();
    let path = source.clone();
    std::thread::spawn(move || {
        let result = CalibreLibrary::open(&path).map(|library| library.books().len());
        let _ = tx.send(result.map_err(|e| e.to_string()));
    });
    let outcome = rx.recv_timeout(Duration::from_secs(10));
    assert!(
        outcome.is_ok(),
        "the scan of a metadata.db whose `books` is an endless view did not return in 10 s"
    );
}
