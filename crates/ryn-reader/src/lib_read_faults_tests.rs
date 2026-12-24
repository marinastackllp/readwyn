use super::*;

use std::io::{Cursor, Error, Read, Seek, SeekFrom, Write};
use std::ops::Range;
use std::sync::{Arc, Mutex};

const ENTRIES: [(&str, &[u8]); 7] = [
    (
        "META-INF/container.xml",
        b"<container><rootfiles><rootfile full-path=\"c.opf\" \
          media-type=\"application/oebps-package+xml\"/></rootfiles></container>",
    ),
    ("pic.png", b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0\x01\0\0\0\x01"),
    ("s.css", b"p { text-align: center }"),
    (
        "nav.xhtml",
        b"<nav epub:type=\"toc\"><ol><li><a href=\"b.xhtml\">The Letter</a></li></ol></nav>",
    ),
    (
        "a.xhtml",
        b"<html><body><p>The first chapter.</p></body></html>",
    ),
    (
        "b.xhtml",
        b"<html><head><link rel=\"stylesheet\" href=\"s.css\"/></head><body>\
          <p>The second chapter.</p><img src=\"pic.png\" alt=\"\"/></body></html>",
    ),
    (
        "c.opf",
        b"<package version=\"3.0\"><manifest>\
          <item id=\"n\" href=\"nav.xhtml\" properties=\"nav\" media-type=\"application/xhtml+xml\"/>\
          <item id=\"a\" href=\"a.xhtml\" media-type=\"application/xhtml+xml\"/>\
          <item id=\"b\" href=\"b.xhtml\" media-type=\"application/xhtml+xml\"/>\
          </manifest><spine><itemref idref=\"a\"/><itemref idref=\"b\"/></spine></package>",
    ),
];

type Fault = Arc<Mutex<Range<u64>>>;

struct Disk {
    bytes: Cursor<Vec<u8>>,
    fault: Fault,
}

impl Read for Disk {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if self.fault.lock().unwrap().contains(&self.bytes.position()) {
            return Err(Error::from_raw_os_error(5));
        }
        self.bytes.read(buf)
    }
}

impl Seek for Disk {
    fn seek(&mut self, to: SeekFrom) -> std::io::Result<u64> {
        self.bytes.seek(to)
    }
}

fn book() -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for (name, content) in ENTRIES {
        zip.start_file(name, stored).unwrap();
        zip.write_all(content).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

fn open(dir: &Path) -> ReaderDoc {
    let path = dir.join("book.epub");
    fs::write(&path, book()).unwrap();
    ReaderDoc::open(&path, &dir.join("img")).unwrap()
}

fn on_a_failing_disk(dir: &Path) -> (ReaderDoc, Fault) {
    let fault = Fault::default();
    let disk = Disk {
        bytes: Cursor::new(book()),
        fault: fault.clone(),
    };
    let doc = open(dir);
    doc.epub.replace(Epub::from_reader(disk).unwrap());
    (doc, fault)
}

fn place_of(name: &str) -> Range<u64> {
    let bytes = book();
    let mut windows = bytes.windows(name.len());
    let at = windows.position(|w| w == name.as_bytes()).unwrap();
    let (_, content) = ENTRIES.iter().find(|(entry, _)| *entry == name).unwrap();
    at as u64 - 30..(at + name.len() + content.len()) as u64
}

fn assert_disk_error<T: std::fmt::Debug>(read: Result<T, FormatError>) {
    assert!(
        matches!(&read, Err(FormatError::Io(e)) if e.raw_os_error() == Some(5)),
        "{read:?}"
    );
}

#[test]
fn a_chapter_that_the_disk_does_not_read_is_an_error_until_the_disk_is_back() {
    let dir = tempfile::tempdir().unwrap();
    let whole = open(dir.path()).chapter(1).unwrap();
    let (doc, fault) = on_a_failing_disk(dir.path());
    *fault.lock().unwrap() = 0..u64::MAX;
    assert_disk_error(doc.chapter(1));
    *fault.lock().unwrap() = 0..0;
    assert_eq!(doc.chapter(1).unwrap(), whole);
}

#[test]
fn a_picture_or_a_style_that_the_disk_does_not_read_shows_when_the_disk_is_back() {
    for name in ["pic.png", "s.css"] {
        let dir = tempfile::tempdir().unwrap();
        let whole = open(dir.path()).chapter(1).unwrap();
        let (doc, fault) = on_a_failing_disk(dir.path());
        *fault.lock().unwrap() = place_of(name);
        let part = doc.chapter(1).unwrap();
        assert!(!part.blocks.is_empty() && part != whole, "{name}");
        *fault.lock().unwrap() = 0..0;
        assert_eq!(doc.chapter(1).unwrap(), whole, "{name}");
    }
}

#[test]
fn a_table_of_contents_that_the_disk_does_not_read_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let (doc, fault) = on_a_failing_disk(dir.path());
    let toc = doc.read_toc(&mut doc.epub.borrow_mut()).unwrap();
    assert_eq!(toc[0].title, "The Letter");
    *fault.lock().unwrap() = place_of("nav.xhtml");
    assert_disk_error(doc.read_toc(&mut doc.epub.borrow_mut()));
}

#[test]
fn a_damaged_chapter_is_empty_and_the_others_read() {
    let dir = tempfile::tempdir().unwrap();
    let mut bytes = book();
    let marker = b"The second chapter.";
    let at = bytes.windows(marker.len()).position(|w| w == marker);
    bytes[at.unwrap()] = b'X';
    let path = dir.path().join("book.epub");
    fs::write(&path, bytes).unwrap();
    let doc = ReaderDoc::open(&path, &dir.path().join("img")).unwrap();
    assert!(doc.chapter(1).unwrap().blocks.is_empty());
    assert!(!doc.chapter(0).unwrap().blocks.is_empty());
}
