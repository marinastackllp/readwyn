use super::*;
use crate::test_book::Book;
use crate::test_tree::texts;

use std::io::{Cursor, Error, Read, Seek, SeekFrom};
use std::ops::Range;
use std::sync::{Arc, Mutex};

const ENTRIES: [(&str, &[u8]); 5] = [
    (
        "pic.png",
        b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0\x01\0\0\0\x01",
    ),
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

fn epub() -> Vec<u8> {
    ryn_fixtures::plain_book::epub(&ENTRIES)
}

fn on_a_failing_disk() -> (Book, Fault) {
    let fault = Fault::default();
    let disk = Disk {
        bytes: Cursor::new(epub()),
        fault: fault.clone(),
    };
    let book = Book::of(&epub());
    book.doc.epub.replace(Epub::from_reader(disk).unwrap());
    (book, fault)
}

fn place_of(name: &str) -> Range<u64> {
    let bytes = epub();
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
    let whole = Book::of(&epub()).doc.chapter(1).unwrap().length;
    let (book, fault) = on_a_failing_disk();
    let doc = &book.doc;
    *fault.lock().unwrap() = 0..u64::MAX;
    assert_disk_error(doc.chapter(1));
    *fault.lock().unwrap() = 0..0;
    let chapter = doc.chapter(1).unwrap();
    assert_eq!((chapter.length, chapter.blocks.len()), (whole, 2));
}

#[test]
fn a_picture_or_a_style_that_the_disk_does_not_read_shows_when_the_disk_is_back() {
    let shown = |doc: &ReaderDoc| {
        let blocks = doc.chapter(1).unwrap().blocks;
        let centered = texts(&blocks)[0].align == ryn_api::TextAlignment::Center;
        let picture = |b: &ryn_api::RenderBlock| matches!(b, ryn_api::RenderBlock::Image(_));
        (blocks.iter().any(picture), centered)
    };
    for (name, part) in [("pic.png", (false, true)), ("s.css", (true, false))] {
        let (book, fault) = on_a_failing_disk();
        let doc = &book.doc;
        *fault.lock().unwrap() = place_of(name);
        assert_eq!(shown(doc), part, "{name}");
        *fault.lock().unwrap() = 0..0;
        assert_eq!(shown(doc), (true, true), "{name}");
    }
}

#[test]
fn a_table_of_contents_that_the_disk_does_not_read_is_an_error() {
    let (book, fault) = on_a_failing_disk();
    let doc = &book.doc;
    let toc = doc.read_toc(&mut doc.epub.borrow_mut()).unwrap();
    assert_eq!(toc[0].title, "The Letter");
    *fault.lock().unwrap() = place_of("nav.xhtml");
    assert_disk_error(doc.read_toc(&mut doc.epub.borrow_mut()));
}

#[test]
fn a_damaged_chapter_is_empty_and_the_others_read() {
    let mut bytes = epub();
    let marker = b"The second chapter.";
    let at = bytes.windows(marker.len()).position(|w| w == marker);
    bytes[at.unwrap()] = b'X';
    let book = Book::of(&bytes);
    let doc = &book.doc;
    assert!(doc.chapter(1).unwrap().blocks.is_empty());
    assert!(!doc.chapter(0).unwrap().blocks.is_empty());
}
