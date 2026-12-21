//! A spine document whose bytes are another kind of file shows as an empty chapter.

use super::*;

use std::io::Write;

#[test]
fn a_chapter_that_is_a_mobi_file_shows_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("book.epub");
    let mut zip = zip::ZipWriter::new(fs::File::create(&path).unwrap());
    let options = zip::write::SimpleFileOptions::default();
    let mut mobi = vec![0u8; 60];
    mobi[..11].copy_from_slice(b"Hidden Mobi");
    mobi.extend_from_slice(b"BOOKMOBI");
    mobi.extend_from_slice(&[0, 0, 0, 1]);
    let entries: [(&str, &[u8]); 4] = [
        (
            "META-INF/container.xml",
            b"<container><rootfiles><rootfile full-path=\"c.opf\" media-type=\"application/oebps-package+xml\"/></rootfiles></container>",
        ),
        (
            "c.opf",
            b"<package version=\"3.0\"><manifest><item id=\"a\" href=\"a.xhtml\" media-type=\"application/xhtml+xml\"/><item id=\"b\" href=\"b.xhtml\" media-type=\"application/xhtml+xml\"/></manifest><spine><itemref idref=\"a\"/><itemref idref=\"b\"/></spine></package>",
        ),
        ("a.xhtml", b"<html><body><p>ZOO-REAL-CHAPTER</p></body></html>"),
        ("b.xhtml", &mobi),
    ];
    for (name, data) in entries {
        zip.start_file(name, options).unwrap();
        zip.write_all(data).unwrap();
    }
    zip.finish().unwrap();
    let doc = ReaderDoc::open(&path, dir.path()).unwrap();
    assert!(!doc.chapter(0).unwrap().blocks.is_empty());
    assert!(doc.chapter(1).unwrap().blocks.is_empty());
    assert!(
        doc.chapter_text(1)
            .is_none_or(|text| !text.text().contains("BOOKMOBI"))
    );
}
