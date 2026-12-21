use super::*;

fn wal_len(path: &Path) -> u64 {
    std::fs::metadata(path.with_extension("db-wal")).map_or(0, |m| m.len())
}

/// A process that stops without closing the cache (a kill, a crash) leaves the changes in
/// the write-ahead log, and each later process reads through it again
/// (`docs/storage.md`). The open moves the log into the database.
#[test]
fn the_open_moves_a_log_left_by_a_stopped_process_into_the_database() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("index.db");
    let (cache, _) = Cache::open(&path).unwrap();
    cache
        .conn
        .execute_batch(
            "PRAGMA wal_autocheckpoint = 0;
             CREATE TABLE filler (x BLOB);
             WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 500)
             INSERT INTO filler SELECT randomblob(4000) FROM n;",
        )
        .unwrap();
    // The stopped process: no close, so no checkpoint.
    std::mem::forget(cache);
    assert!(wal_len(&path) > 1_000_000, "the log holds the changes");

    let (cache, fresh) = Cache::open(&path).unwrap();
    assert!(!fresh);
    assert_eq!(wal_len(&path), 0, "the open emptied the log");
    let rows: i64 = cache
        .conn
        .query_row("SELECT COUNT(*) FROM filler", [], |r| r.get(0))
        .unwrap();
    assert_eq!(rows, 500, "the changes are in the database");
}
