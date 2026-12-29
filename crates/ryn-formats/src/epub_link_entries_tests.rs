use std::io::{Cursor, Write};

use super::*;

use crate::test_zip::{CONTAINER, file_of};
use crate::{BookText, ChapterText};

const OPF: &str = "<package version=\"3.0\"><manifest><item id=\"c1\" href=\"ch1.xhtml\" media-type=\"application/xhtml+xml\"/><item id=\"c2\" href=\"ch2.xhtml\" media-type=\"application/xhtml+xml\"/><item id=\"cover\" href=\"images/cover.png\" media-type=\"image/png\" properties=\"cover-image\"/></manifest><spine><itemref idref=\"c1\"/><itemref idref=\"c2\"/></spine></package>";

fn linked_book() -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for (name, data) in [
        ("META-INF/container.xml", CONTAINER),
        ("OPS/content.opf", OPF.as_bytes()),
        (
            "OPS/ch1.xhtml",
            b"<html><body><p>Zoo chapter one.</p></body></html>".as_slice(),
        ),
    ] {
        zip.start_file(name, stored).unwrap();
        zip.write_all(data).unwrap();
    }
    zip.add_symlink("OPS/ch2.xhtml", "/etc/passwd", stored)
        .unwrap();
    let mut cover = Cursor::new(Vec::new());
    image::GrayImage::new(1, 1)
        .write_to(&mut cover, image::ImageFormat::Png)
        .unwrap();
    zip.start_file("OPS/images/cover.png", stored).unwrap();
    zip.write_all(&cover.into_inner()).unwrap();
    zip.finish().unwrap().into_inner()
}

/// Such an entry holds a whole file, so only its mode says that it is a link.
fn make_a_link(bytes: &mut [u8], name: &str) {
    let at = bytes
        .windows(name.len())
        .rposition(|window| window == name.as_bytes())
        .unwrap();
    let entry = at - 46;
    assert_eq!(&bytes[entry..entry + 4], b"PK\x01\x02");
    bytes[entry + 38..entry + 42].copy_from_slice(&(0o120_777_u32 << 16).to_le_bytes());
}

#[test]
fn a_link_entry_is_a_link_and_a_file_entry_is_not() {
    let mut archive = open_zip(Cursor::new(linked_book())).unwrap();
    let link = archive.index_for_name("OPS/ch2.xhtml").unwrap();
    assert!(is_link_entry(&archive.by_index(link).unwrap()));
    let file = archive.index_for_name("OPS/ch1.xhtml").unwrap();
    assert!(!is_link_entry(&archive.by_index(file).unwrap()));
}

#[test]
fn a_link_entry_does_not_read() {
    let file = file_of(&linked_book());
    let mut book = Book::open(file.path()).unwrap();
    assert_eq!(book.read_entry("OPS/ch2.xhtml").unwrap(), None);
    assert_eq!(book.read_entry("ops/CH2.xhtml").unwrap(), None);
    assert_eq!(book.entry_name("OPS/ch2.xhtml"), None);
    assert!(book.read_entry("OPS/ch1.xhtml").unwrap().is_some());
}

#[test]
fn the_text_of_a_book_holds_no_target_of_a_link() {
    let file = file_of(&linked_book());
    let text = BookText::open_for_reading(file.path()).unwrap();
    let first = text.chapter("OPS/ch1.xhtml").unwrap().text();
    assert!(first.contains("Zoo chapter one."), "{first}");
    let second = text
        .chapter("OPS/ch2.xhtml")
        .map(ChapterText::text)
        .unwrap_or_default();
    assert_eq!(second, "");
}

#[test]
fn the_cover_is_no_link() {
    let mut bytes = linked_book();
    let cover = |bytes: &[u8]| Book::from_bytes(bytes.to_vec()).unwrap().cover().unwrap();
    assert!(cover(&bytes).is_some());
    make_a_link(&mut bytes, "OPS/images/cover.png");
    assert!(cover(&bytes).is_none());
}

#[test]
fn the_entry_name_is_the_name_of_the_entry_that_a_read_finds() {
    let file = file_of(&linked_book());
    let mut book = Book::open(file.path()).unwrap();
    assert_eq!(
        book.entry_name("OPS/ch1.xhtml").as_deref(),
        Some("OPS/ch1.xhtml")
    );
    assert_eq!(
        book.entry_name("ops/CH1.XHTML").as_deref(),
        Some("OPS/ch1.xhtml")
    );
    assert_eq!(book.entry_name("OPS/missing.xhtml"), None);
}
