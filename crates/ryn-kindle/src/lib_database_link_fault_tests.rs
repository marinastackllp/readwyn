use super::*;

fn database_error(extended_code: i32) -> KindleError {
    KindleError::Database(rusqlite::Error::SqliteFailure(
        rusqlite::ffi::Error::new(extended_code),
        None,
    ))
}

#[test]
fn a_database_behind_a_link_is_no_fault() {
    assert_eq!(database_error(14 | (6 << 8)).fault(), None);
    assert_eq!(
        database_error(14).fault(),
        Some(ryn_api::fault::Fault::DeviceGone)
    );
}
