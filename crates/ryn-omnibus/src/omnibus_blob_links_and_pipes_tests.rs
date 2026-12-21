//! A merge and a split do not read an EPUB blob that is a link, a named pipe, or a device
//! (a library folder that another device wrote,
//! `docs/security.md`, "Local storage").

use super::*;

#[test]
fn an_epub_blob_that_is_a_named_pipe_is_not_read_and_does_not_wait() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("book.epub");
    let status = std::process::Command::new("mkfifo")
        .arg(&path)
        .status()
        .unwrap();
    assert!(status.success());
    assert_eq!(
        read(&path).unwrap_err().message,
        text!("core-blob-not-a-file")
    );
}

#[test]
fn an_epub_blob_that_links_out_of_the_library_is_not_read() {
    let dir = tempfile::tempdir().unwrap();
    let outside = dir.path().join("outside.epub");
    std::fs::write(&outside, b"PK").unwrap();
    let path = dir.path().join("book.epub");
    std::os::unix::fs::symlink(&outside, &path).unwrap();
    assert_eq!(
        read(&path).unwrap_err().message,
        text!("core-blob-not-a-file")
    );
}
