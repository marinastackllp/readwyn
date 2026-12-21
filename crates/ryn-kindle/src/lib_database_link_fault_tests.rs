//! A `vocab.db` that SQLite does not open because a link came into its path after the check
//! of the links is no fault of the computer: SQLite opens no link (`SQLITE_OPEN_NOFOLLOW`),
//! and the sync leaves out My Words (`docs/storage.md`, "Faults of the computer"). Another
//! database that SQLite cannot open is the e-reader that left.

use super::*;

fn database_error(extended_code: i32) -> KindleError {
    KindleError::Database(rusqlite::Error::SqliteFailure(
        rusqlite::ffi::Error::new(extended_code),
        None,
    ))
}

#[test]
fn a_database_behind_a_link_is_no_fault() {
    // SQLITE_CANTOPEN_SYMLINK.
    assert_eq!(database_error(14 | (6 << 8)).fault(), None);
    // SQLITE_CANTOPEN.
    assert_eq!(
        database_error(14).fault(),
        Some(ryn_api::fault::Fault::DeviceGone)
    );
}
