//! The reader resolves each entry of the table of contents with a map from the path to
//! its spine index (`ReaderDoc::chapter_index`), so a book file with a long spine and a
//! long table of contents opens in linear time (`docs/security.md`).
//!
//! The book: a spine of 100,000 references to one short document and then one reference
//! to a second document (`docs/security.md`: "A reference that a file repeats (a spine
//! item ...) is read once"), and a navigation document with 20,000 links to the second
//! document. The package file has about 2 MB and the navigation document about 1 MB.

use std::fs;
use std::io::Write;
use std::path::Path;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use ryn_reader::ReaderDoc;

const SPINE: usize = 100_000;
const LINKS: usize = 20_000;
const LIMIT: Duration = Duration::from_secs(30);

fn write_book(path: &Path) {
    let mut opf = String::with_capacity(SPINE * 24 + 1024);
    opf.push_str(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\
         <package xmlns=\"http://www.idpf.org/2007/opf\" version=\"3.0\" unique-identifier=\"uid\">\
         <metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\">\
         <dc:identifier id=\"uid\">urn:uuid:00000000-0000-4000-8000-000000000006</dc:identifier>\
         <dc:title>Long spine</dc:title><dc:language>en</dc:language></metadata>\
         <manifest>\
         <item id=\"nav\" href=\"nav.xhtml\" media-type=\"application/xhtml+xml\" properties=\"nav\"/>\
         <item id=\"a\" href=\"a.xhtml\" media-type=\"application/xhtml+xml\"/>\
         <item id=\"b\" href=\"b.xhtml\" media-type=\"application/xhtml+xml\"/>\
         </manifest><spine>",
    );
    for _ in 0..SPINE {
        opf.push_str("<itemref idref=\"a\"/>");
    }
    opf.push_str("<itemref idref=\"b\"/></spine></package>");

    let mut nav = String::with_capacity(LINKS * 48 + 512);
    nav.push_str(
        "<html xmlns=\"http://www.w3.org/1999/xhtml\" xmlns:epub=\"http://www.idpf.org/2007/ops\">\
         <head><title>Contents</title></head><body><nav epub:type=\"toc\"><ol>",
    );
    for i in 0..LINKS {
        nav.push_str(&format!("<li><a href=\"b.xhtml\">Part {i}</a></li>"));
    }
    nav.push_str("</ol></nav></body></html>");

    let mut zip = zip::ZipWriter::new(fs::File::create(path).unwrap());
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let entries: [(&str, &[u8]); 6] = [
        ("mimetype", b"application/epub+zip"),
        (
            "META-INF/container.xml",
            b"<?xml version=\"1.0\"?><container version=\"1.0\" xmlns=\"urn:oasis:names:tc:opendocument:xmlns:container\"><rootfiles><rootfile full-path=\"content.opf\" media-type=\"application/oebps-package+xml\"/></rootfiles></container>",
        ),
        ("content.opf", opf.as_bytes()),
        ("nav.xhtml", nav.as_bytes()),
        (
            "a.xhtml",
            b"<html xmlns=\"http://www.w3.org/1999/xhtml\"><body><p>A short page.</p></body></html>",
        ),
        (
            "b.xhtml",
            b"<html xmlns=\"http://www.w3.org/1999/xhtml\"><body><p>The last page.</p></body></html>",
        ),
    ];
    for (name, content) in entries {
        zip.start_file(name, stored).unwrap();
        zip.write_all(content).unwrap();
    }
    zip.finish().unwrap();
}

#[test]
fn sec_a_long_spine_and_a_long_contents_open_in_bounded_time() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("long-spine.epub");
    write_book(&path);
    let images = dir.path().join("images");

    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let started = Instant::now();
        let opened = ReaderDoc::open(&path, &images).map(|doc| doc.toc().len());
        let _ = sender.send((opened.is_ok(), started.elapsed()));
    });

    match receiver.recv_timeout(LIMIT) {
        Ok((opened, _)) => assert!(opened, "the book does not open"),
        Err(mpsc::RecvTimeoutError::Timeout) => panic!(
            "the reader did not open a book of {SPINE} spine references and {LINKS} contents \
             links within {LIMIT:?}: each contents entry searches the whole spine \
             (ReaderDoc::chapter_index)"
        ),
        Err(mpsc::RecvTimeoutError::Disconnected) => panic!("the open of the book panicked"),
    }
}
