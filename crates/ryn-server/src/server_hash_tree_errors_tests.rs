//! The hashes of a copy of an e-reader: a folder or a file that does not read is an error,
//! never a file that is gone. A file that looked gone would make the write-back remove the
//! book from the e-reader (`docs/storage.md`, "The client and the server").

use super::*;

#[test]
fn a_copy_whose_folder_is_gone_has_no_hashes() {
    let dir = tempfile::tempdir().unwrap();
    assert!(hash_tree(&dir.path().join("gone")).is_err());
}

#[cfg(unix)]
#[test]
fn a_file_that_does_not_read_is_an_error() {
    use std::os::unix::fs::PermissionsExt as _;
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("book.kepub.epub");
    fs::write(&file, b"book").unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o000)).unwrap();
    // The superuser reads a file without permission: the test has nothing to show then.
    if File::open(&file).is_ok() {
        ryn_test_rules::skip("the test runs as the superuser, who reads a file without permission");
        return;
    }
    assert!(hash_tree(dir.path()).is_err());
}
