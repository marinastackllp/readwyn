//! A disk fault leaves other bytes at the name of a found cover.

use super::*;

#[test]
fn a_found_cover_replaces_a_damaged_file_of_the_same_name() {
    let dir = tempfile::tempdir().unwrap();
    let path = keep_found(dir.path(), b"a whole cover", "jpg").unwrap();
    std::fs::write(&path, b"a wh").unwrap();
    assert_eq!(
        keep_found(dir.path(), b"a whole cover", "jpg").unwrap(),
        path
    );
    assert_eq!(std::fs::read(&path).unwrap(), b"a whole cover");
}
