//! A blob of a library folder that another device wrote can be a link, a named pipe, or a
//! device (`docs/security.md`, "Local storage").

use super::*;

#[cfg(unix)]
fn mkfifo(path: &Path) {
    let status = std::process::Command::new("mkfifo")
        .arg(path)
        .status()
        .unwrap();
    assert!(status.success());
}

#[test]
fn a_regular_blob_reads_and_a_missing_blob_is_an_error_of_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("book.epub");
    std::fs::write(&path, b"a book").unwrap();
    assert!(check(&path).is_ok());
    assert_eq!(read(&path).unwrap(), b"a book");
    let missing = dir.path().join("missing.epub");
    assert!(check(&missing).is_ok());
    let error = read(&missing).unwrap_err();
    assert_eq!(error.kind, ryn_api::ErrorKind::Io);
}

#[cfg(unix)]
#[test]
fn a_blob_that_links_to_an_endless_device_is_not_a_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("book.mobi");
    std::os::unix::fs::symlink("/dev/urandom", &path).unwrap();
    assert_eq!(
        check(&path).unwrap_err().message,
        text!("core-blob-not-a-file")
    );
    assert_eq!(
        read(&path).unwrap_err().message,
        text!("core-blob-not-a-file")
    );
}

#[cfg(unix)]
#[test]
fn a_blob_that_links_to_a_file_outside_the_library_is_not_read() {
    let dir = tempfile::tempdir().unwrap();
    let outside = dir.path().join("secret.txt");
    std::fs::write(&outside, b"not a book of the library").unwrap();
    let path = dir.path().join("book.epub");
    std::os::unix::fs::symlink(&outside, &path).unwrap();
    assert_eq!(
        read(&path).unwrap_err().message,
        text!("core-blob-not-a-file")
    );
}

#[cfg(unix)]
#[test]
fn a_blob_that_is_a_named_pipe_is_not_read_and_does_not_wait() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("book.epub");
    mkfifo(&path);
    assert_eq!(
        read(&path).unwrap_err().message,
        text!("core-blob-not-a-file")
    );
}
