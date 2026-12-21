use super::*;

/// Another connection holds the cache in the locking mode EXCLUSIVE, so no other connection
/// reads it. The open fails with the fault of a file in use, and the cache keeps its files
/// and its rows: an error of the read is no other schema version.
#[test]
fn an_open_of_a_cache_that_another_connection_locks_fails_and_keeps_the_cache() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("index.db");
    let (cache, _) = Cache::open(&path).unwrap();
    cache
        .conn
        .execute_batch("CREATE TABLE kept (x INTEGER); INSERT INTO kept VALUES (7);")
        .unwrap();
    drop(cache);

    let other = Connection::open(&path).unwrap();
    other
        .execute_batch("PRAGMA locking_mode = EXCLUSIVE; BEGIN EXCLUSIVE; COMMIT;")
        .unwrap();
    let error = Cache::open(&path)
        .err()
        .expect("the open of a locked cache fails");
    assert_eq!(
        error.fault(),
        Some(ryn_api::fault::Fault::FileInUse),
        "{error}"
    );
    drop(other);

    assert!(path.exists(), "the cache file stays");
    let (cache, fresh) = Cache::open(&path).unwrap();
    assert!(!fresh, "the cache was not made again");
    let kept: i64 = cache
        .conn
        .query_row("SELECT x FROM kept", [], |r| r.get(0))
        .unwrap();
    assert_eq!(kept, 7, "the rows stay");
}
