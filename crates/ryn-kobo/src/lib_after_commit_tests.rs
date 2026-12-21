//! A failed read-back check after the commit keeps the fault of its error
//! (`docs/storage.md`, "Faults of the computer").

use super::*;

#[test]
fn a_disk_error_of_the_check_after_the_commit_keeps_its_fault() {
    let sqlite = rusqlite::Error::SqliteFailure(
        rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_IOERR),
        Some("disk I/O error".into()),
    );
    let error = KoboError::AfterCommit(Box::new(KoboError::Database(sqlite)));
    assert_eq!(error.fault(), Some(ryn_api::fault::Fault::DeviceGone));
    assert!(error.to_string().ends_with("(after the commit)"), "{error}");
}

#[test]
fn a_check_that_finds_a_wrong_row_after_the_commit_has_no_fault() {
    let error = KoboError::AfterCommit(Box::new(KoboError::Invalid("a row is missing".into())));
    assert_eq!(error.fault(), None);
}
