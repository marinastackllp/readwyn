//! The reader opens a book with a long spine in linear time also when the spine names
//! chapter files that the archive does not have (`docs/security.md`).
//!
//! `ReaderDoc::open` fills its map from a chapter path to its spine index with
//! `BookText::chapter_path` for each spine path. A path that no chapter has must not be
//! compared with every chapter path (exact, NFC, and ASCII case).
//!
//! The book: 4,000 chapter files that the archive has, and 4,000 spine items whose files
//! it does not have. All paths are in one folder with a name of 300 characters, so each
//! compare reads the whole path. The package file has about 2.6 MB, the archive about
//! 2.8 MB. A linear open of this book takes a few seconds, also in a debug build.

use std::fs;
use std::io::Write;
use std::path::Path;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use ryn_reader::ReaderDoc;

/// The chapter files that the archive has.
const PRESENT: usize = 4_000;
/// The spine items whose files the archive does not have.
const MISSING: usize = 4_000;
/// The length of the folder name of every document.
const FOLDER: usize = 300;
const LIMIT: Duration = Duration::from_secs(30);

fn write_book(path: &Path) {
    let folder = "d".repeat(FOLDER);
    let mut manifest = String::with_capacity((PRESENT + MISSING) * (FOLDER + 96));
    let mut spine = String::with_capacity((PRESENT + MISSING) * 32);
    for i in 0..PRESENT {
        manifest.push_str(&format!(
            "<item id=\"c{i}\" href=\"{folder}/c{i:05}.xhtml\" media-type=\"application/xhtml+xml\"/>"
        ));
        spine.push_str(&format!("<itemref idref=\"c{i}\"/>"));
    }
    for i in 0..MISSING {
        manifest.push_str(&format!(
            "<item id=\"m{i}\" href=\"{folder}/m{i:05}.xhtml\" media-type=\"application/xhtml+xml\"/>"
        ));
        spine.push_str(&format!("<itemref idref=\"m{i}\"/>"));
    }
    let opf = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\
         <package xmlns=\"http://www.idpf.org/2007/opf\" version=\"2.0\" unique-identifier=\"uid\">\
         <metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\">\
         <dc:identifier id=\"uid\">urn:uuid:00000000-0000-4000-8000-000000000901</dc:identifier>\
         <dc:title>Missing chapters</dc:title><dc:language>en</dc:language></metadata>\
         <manifest>{manifest}</manifest><spine>{spine}</spine></package>"
    );

    let file = std::io::BufWriter::new(fs::File::create(path).unwrap());
    let mut zip = zip::ZipWriter::new(file);
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    zip.start_file("mimetype", stored).unwrap();
    zip.write_all(b"application/epub+zip").unwrap();
    zip.start_file("META-INF/container.xml", stored).unwrap();
    zip.write_all(
        b"<?xml version=\"1.0\"?><container version=\"1.0\" xmlns=\"urn:oasis:names:tc:opendocument:xmlns:container\"><rootfiles><rootfile full-path=\"OEBPS/content.opf\" media-type=\"application/oebps-package+xml\"/></rootfiles></container>",
    )
    .unwrap();
    zip.start_file("OEBPS/content.opf", stored).unwrap();
    zip.write_all(opf.as_bytes()).unwrap();
    for i in 0..PRESENT {
        zip.start_file(format!("OEBPS/{folder}/c{i:05}.xhtml"), stored)
            .unwrap();
        write!(
            zip,
            "<html xmlns=\"http://www.w3.org/1999/xhtml\"><body><p>Chapter {i}.</p></body></html>"
        )
        .unwrap();
    }
    zip.finish().unwrap();
}

#[test]
fn sec_a_long_spine_of_missing_files_opens_in_bounded_time() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("missing-chapters.epub");
    write_book(&path);
    let images = dir.path().join("images");

    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let started = Instant::now();
        let opened = ReaderDoc::open(&path, &images).map(|doc| doc.chapters().len());
        let _ = sender.send((opened.ok(), started.elapsed()));
    });

    match receiver.recv_timeout(LIMIT) {
        Ok((chapters, _)) => assert_eq!(
            chapters,
            Some(PRESENT + MISSING),
            "the book opens with its whole spine"
        ),
        Err(mpsc::RecvTimeoutError::Timeout) => panic!(
            "the reader did not open a book of {PRESENT} chapters and {MISSING} spine items \
             without a file within {LIMIT:?}: ReaderDoc::open looks up each spine path with \
             BookText::chapter_path, which compares a path that is not a chapter with every \
             chapter path (same_path), so the open takes missing paths times chapters"
        ),
        Err(mpsc::RecvTimeoutError::Disconnected) => panic!("the open of the book panicked"),
    }
}
