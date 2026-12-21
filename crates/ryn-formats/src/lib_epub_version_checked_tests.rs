//! The version of an EPUB package, with a read error of the disk as an error
//! ([`epub_version_checked`]): a sync never picks another file of the book because the disk
//! failed one read (`docs/devices/kobo.md`, "A sync that stops").

use super::*;
use std::io::Write as _;

/// An EPUB with only a package file of the version `version`.
fn epub(path: &Path, version: &str) {
    let file = std::fs::File::create(path).unwrap();
    let mut zip = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default();
    zip.start_file("mimetype", options).unwrap();
    zip.write_all(b"application/epub+zip").unwrap();
    zip.start_file("META-INF/container.xml", options).unwrap();
    zip.write_all(
        br#"<?xml version="1.0"?><container><rootfiles><rootfile full-path="content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#,
    )
    .unwrap();
    zip.start_file("content.opf", options).unwrap();
    zip.write_all(format!(r#"<package version="{version}"><manifest/></package>"#).as_bytes())
        .unwrap();
    zip.finish().unwrap();
}

#[test]
fn the_version_of_an_epub_is_read() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("book.epub");
    epub(&path, "3.0");
    assert_eq!(epub_version_checked(&path).unwrap().as_deref(), Some("3.0"));
    assert_eq!(epub_version(&path).as_deref(), Some("3.0"));
}

#[test]
fn a_file_that_is_no_epub_has_no_version() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("book.epub");
    std::fs::write(&path, b"no zip archive").unwrap();
    assert_eq!(epub_version_checked(&path).unwrap(), None);
}

#[cfg(unix)]
#[test]
fn a_file_that_the_disk_cannot_read_is_an_error_not_a_book_without_a_version() {
    let dir = tempfile::tempdir().unwrap();
    // A folder opens, but its read fails: it stands for a read error of the disk.
    let path = dir.path().join("book.epub");
    std::fs::create_dir(&path).unwrap();
    assert!(matches!(
        epub_version_checked(&path),
        Err(FormatError::Io(_))
    ));
    assert_eq!(epub_version(&path), None);
}
