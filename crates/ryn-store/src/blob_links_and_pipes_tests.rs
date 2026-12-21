//! A library folder that another device wrote can hold a link, a named pipe, or a device
//! under the name of a blob (`docs/security.md`, "Local storage").

use super::*;

#[test]
fn a_regular_file_reads_and_a_missing_blob_is_only_missing() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("book.epub");
    fs::write(&path, b"a book").unwrap();
    assert!(!is_not_regular(&path));
    assert_eq!(read_regular(&path).unwrap(), b"a book");
    let missing = dir.path().join("missing.epub");
    assert!(!is_not_regular(&missing));
    assert!(read_regular(&missing).is_err());
}

#[cfg(unix)]
#[test]
fn a_link_to_a_device_does_not_read() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("book.mobi");
    std::os::unix::fs::symlink("/dev/zero", &path).unwrap();
    assert!(is_not_regular(&path));
    let error = read_regular(&path).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
}

#[cfg(unix)]
#[test]
fn a_named_pipe_without_a_writer_does_not_read_and_does_not_wait() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("book.epub");
    let status = std::process::Command::new("mkfifo")
        .arg(&path)
        .status()
        .unwrap();
    assert!(status.success());
    assert!(is_not_regular(&path));
    assert!(read_regular(&path).is_err());
}

#[cfg(unix)]
#[test]
fn a_link_to_a_regular_file_reads_but_is_not_a_regular_blob() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("chosen.epub");
    fs::write(&target, b"a book").unwrap();
    let link = dir.path().join("link.epub");
    std::os::unix::fs::symlink(&target, &link).unwrap();
    // The user can choose a link to a book; a blob is never a link.
    assert_eq!(read_regular(&link).unwrap(), b"a book");
    assert!(is_not_regular(&link));
}
