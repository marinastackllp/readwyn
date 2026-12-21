use std::io::Write;
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;

use ryn_api::Format;
use ryn_formats::{extract_text, read_metadata};

const EPUB_CONTAINER: &[u8] = br#"<?xml version="1.0"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
  <rootfiles><rootfile full-path="OPS/package.opf" media-type="application/oebps-package+xml"/></rootfiles>
</container>"#;

/// Builds an EPUB file with the package file `opf` at `OPS/package.opf` and the other
/// `entries`. The `mimetype` entry is stored; the other entries are deflated.
fn epub_zip(opf: &[u8], entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let deflated = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    zip.start_file("mimetype", stored).unwrap();
    zip.write_all(b"application/epub+zip").unwrap();
    zip.start_file("META-INF/container.xml", deflated).unwrap();
    zip.write_all(EPUB_CONTAINER).unwrap();
    zip.start_file("OPS/package.opf", deflated).unwrap();
    zip.write_all(opf).unwrap();
    for (name, bytes) in entries {
        zip.start_file(*name, deflated).unwrap();
        zip.write_all(bytes).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

/// Writes `bytes` to a new temporary folder. The folder lives as long as the guard.
fn write_epub(bytes: &[u8]) -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("book.epub");
    std::fs::write(&path, bytes).unwrap();
    (dir, path)
}

fn within_10_s<T: Send + 'static>(job: impl FnOnce() -> T + Send + 'static) -> Option<T> {
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = sender.send(job());
    });
    receiver.recv_timeout(Duration::from_secs(10)).ok()
}

/// A spine that lists one document many times can make a reader decompress and parse
/// that document once for each `itemref`. The file is small (the document is 2 MB of
/// tags that deflate to a few KB, and the spine repeats one short line), but the work
/// then grows with the product of the two: 3,000 x 2 MB = 6 GB of decompression and
/// tokenizing. The reader must bound this work.
#[test]
fn fuzz_extract_text_with_a_repeated_spine_document_finishes() {
    const REFS: usize = 3_000;
    let mut opf = String::from(
        r#"<?xml version="1.0"?>
<package xmlns="http://www.idpf.org/2007/opf" version="2.0">
  <metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:title>Spine</dc:title></metadata>
  <manifest><item id="c" href="c.xhtml" media-type="application/xhtml+xml"/></manifest>
  <spine>"#,
    );
    for _ in 0..REFS {
        opf.push_str(r#"<itemref idref="c"/>"#);
    }
    opf.push_str("</spine>\n</package>");
    // Inline tags without text: each pass of the reader tokenizes all of them and keeps
    // no text, so the memory of the test stays small.
    let document = "<b></b>".repeat(2 * 1024 * 1024 / 7);
    let bytes = epub_zip(opf.as_bytes(), &[("OPS/c.xhtml", document.as_bytes())]);
    assert!(bytes.len() < 512 * 1024, "the test file is small");
    let (_dir, path) = write_epub(&bytes);

    let result = within_10_s(move || extract_text(&path, Format::Epub).map(|t| t.len()));
    let Some(result) = result else {
        panic!(
            "extract_text did not finish in 10 s for a spine of {REFS} references to one document"
        );
    };
    // Either an error or a short text is right: the document has no text.
    if let Ok(len) = result {
        assert_eq!(len, 0, "the document has no text");
    }
}

/// If the metadata reader removes duplicate subjects with a linear search of the subjects
/// that it kept, `n` distinct subjects take about n^2 / 2 string comparisons. A package
/// file with 200,000 distinct subjects (about 6 MB, a few hundred KB deflated) then takes
/// 2 x 10^10 comparisons. The reader must bound this work.
#[test]
fn fuzz_read_metadata_with_many_distinct_subjects_finishes() {
    const SUBJECTS: usize = 200_000;
    let mut opf = String::from(
        r#"<?xml version="1.0"?>
<package xmlns="http://www.idpf.org/2007/opf" version="2.0">
  <metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:title>Subjects</dc:title>"#,
    );
    for i in 0..SUBJECTS {
        opf.push_str(&format!("<dc:subject>s{i:07}</dc:subject>"));
    }
    opf.push_str("</metadata>\n<manifest/>\n<spine/>\n</package>");
    let bytes = epub_zip(opf.as_bytes(), &[]);
    let (_dir, path) = write_epub(&bytes);

    let result = within_10_s(move || read_metadata(&path, Format::Epub).map(|m| m.subjects.len()));
    let Some(result) = result else {
        panic!("read_metadata did not finish in 10 s for {SUBJECTS} distinct subjects");
    };
    // Either an error or a bounded list of subjects is right.
    if let Ok(count) = result {
        assert!(count <= SUBJECTS, "no more subjects than the file has");
    }
}
