use super::*;

/// "database is locked" means that another connection, of another program or process,
/// holds the database: the user closes that program (`docs/storage.md`, "Messages").
#[test]
fn a_database_that_another_connection_locks_is_a_file_in_use() {
    // SQLITE_BUSY, SQLITE_LOCKED, and the extended codes SQLITE_BUSY_RECOVERY and
    // SQLITE_LOCKED_SHAREDCACHE.
    for code in [5, 6, 5 | (1 << 8), 6 | (1 << 8)] {
        assert_eq!(
            Fault::of_sqlite(code),
            Some(Fault::FileInUse),
            "code {code}"
        );
    }
}
