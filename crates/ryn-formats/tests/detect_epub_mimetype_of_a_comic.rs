//! An archive whose `mimetype` entry names an EPUB but that holds only page images is a
//! comic.

mod common;

use std::io::Write;

use common::write_temp;
use ryn_api::Format;
use ryn_formats::detect_format;

fn zip_of(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for (name, bytes) in entries {
        zip.start_file(*name, stored).unwrap();
        zip.write_all(bytes).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

#[test]
fn an_epub_mimetype_before_pages_only_is_a_comic() {
    let bytes = zip_of(&[
        ("mimetype", b"application/epub+zip"),
        ("001.jpg", b"page"),
        ("002.jpg", b"page"),
    ]);
    let (_d, path) = write_temp("Pages.epub", &bytes);
    assert_eq!(detect_format(&path), Some(Format::Cbz));
}

#[test]
fn an_epub_with_its_container_stays_an_epub() {
    let bytes = zip_of(&[
        ("mimetype", b"application/epub+zip"),
        ("META-INF/container.xml", b"<container/>"),
        ("cover.jpg", b"page"),
    ]);
    let (_d, path) = write_temp("Book.epub", &bytes);
    assert_eq!(detect_format(&path), Some(Format::Epub));
    // A broken EPUB without pages stays an EPUB, and its reader gives the error.
    let bytes = zip_of(&[("mimetype", b"application/epub+zip"), ("a.txt", b"x")]);
    let (_d, path) = write_temp("Broken.epub", &bytes);
    assert_eq!(detect_format(&path), Some(Format::Epub));
}
