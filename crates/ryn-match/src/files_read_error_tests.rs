//! A read of a file that fails with an error of the system gives no fact: the panel reads
//! the file again later (`docs/library/health.md`). A file that reads but is broken gives
//! its fact.

use super::*;

fn blob(extension: &str) -> BlobRef {
    BlobRef {
        hash: "0".repeat(64),
        extension: extension.to_owned(),
    }
}

#[test]
fn a_cover_that_does_not_read_gives_no_fact() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("gone.jpg");
    assert!(matches!(
        read(UncheckedFile::Cover { blob: blob("jpg") }, &missing),
        Read::Unread
    ));
}

#[test]
fn a_cover_that_is_no_image_gives_no_size() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("cover.jpg");
    std::fs::write(&path, b"not an image").unwrap();
    assert!(matches!(
        read(UncheckedFile::Cover { blob: blob("jpg") }, &path),
        Read::Cover(_, None)
    ));
}

#[test]
fn an_epub_that_does_not_read_gives_no_fact() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("gone.epub");
    assert!(matches!(
        read(UncheckedFile::Epub { blob: blob("epub") }, &missing),
        Read::Unread
    ));
}

#[test]
fn a_text_that_does_not_read_gives_no_fact() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("gone.epub");
    let file = UncheckedFile::Text {
        book: ryn_api::BookId(1),
        blob: blob("epub"),
        format: Format::Epub,
    };
    assert!(matches!(read(file, &missing), Read::Unread));
}

/// A cover that opens but whose read fails (a disk error) gives no fact: the panel must not
/// keep "no size" for a cover that it could not read. The memory file of this process opens
/// and is a regular file, and its read at the start fails with an error of the system.
#[cfg(target_os = "linux")]
#[test]
fn a_cover_whose_read_fails_gives_no_fact() {
    let memory = std::path::PathBuf::from(format!("/proc/{}/mem", std::process::id()));
    assert!(std::fs::File::open(&memory).is_ok());
    assert!(matches!(
        read(UncheckedFile::Cover { blob: blob("jpg") }, &memory),
        Read::Unread
    ));
}
