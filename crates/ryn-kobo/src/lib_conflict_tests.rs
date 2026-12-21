//! A write that meets a row of the database that is there already is a conflict: the plan
//! of the sync is out of date. It is no fault of the computer.

use super::*;

#[test]
fn a_row_that_is_there_already_is_a_conflict() {
    let conn = rusqlite::Connection::open_in_memory().unwrap();
    conn.execute_batch("CREATE TABLE Bookmark (BookmarkID TEXT PRIMARY KEY);")
        .unwrap();
    let insert = "INSERT INTO Bookmark (BookmarkID) VALUES ('a')";
    conn.execute(insert, []).unwrap();
    let error = KoboError::from(conn.execute(insert, []).unwrap_err());
    assert!(error.is_conflict());
    assert_eq!(error.fault(), None);
    assert!(!KoboError::Invalid("x".into()).is_conflict());
}
