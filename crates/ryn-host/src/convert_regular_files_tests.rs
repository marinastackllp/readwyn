//! The converter reads only a regular file: a blob that a library folder of another
//! device holds as a link to a device would fill the memory (`docs/security.md`, "Local
//! storage").

use super::*;

#[cfg(unix)]
#[test]
fn a_blob_that_links_to_an_endless_device_fails_and_reads_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("book.mobi");
    std::os::unix::fs::symlink("/dev/urandom", &path).unwrap();
    assert!(matches!(convert(&path), Outcome::Failed(_)));
}

#[cfg(unix)]
#[test]
fn a_named_pipe_without_a_writer_fails_and_does_not_wait() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("book.mobi");
    let status = std::process::Command::new("mkfifo")
        .arg(&path)
        .status()
        .unwrap();
    assert!(status.success());
    assert!(matches!(convert(&path), Outcome::Failed(_)));
}
