//! A spine document whose bytes are another kind of file has no text in the reader.

use super::*;

use crate::test_zip::{file_of, stored_zip};

#[test]
fn a_document_that_is_a_mobi_file_has_no_text() {
    let opf = "<package version=\"3.0\"><manifest><item id=\"c1\" href=\"ch1.xhtml\" media-type=\"application/xhtml+xml\"/><item id=\"c2\" href=\"ch2.xhtml\" media-type=\"application/xhtml+xml\"/></manifest><spine><itemref idref=\"c1\"/><itemref idref=\"c2\"/></spine></package>";
    let mut mobi = vec![0u8; 60];
    mobi[..11].copy_from_slice(b"Hidden Mobi");
    mobi.extend_from_slice(b"BOOKMOBI");
    mobi.extend_from_slice(&[0, 0, 0, 1]);
    let file = file_of(&stored_zip(&[
        ("OPS/content.opf".into(), opf.as_bytes().to_vec()),
        (
            "OPS/ch1.xhtml".into(),
            b"<html><body><p>ZOO-REAL-CHAPTER</p></body></html>".to_vec(),
        ),
        ("OPS/ch2.xhtml".into(), mobi),
    ]));
    let text = BookText::open_for_reading(file.path()).unwrap();
    let first = text.chapter("OPS/ch1.xhtml").unwrap().text();
    assert!(first.contains("ZOO-REAL-CHAPTER"), "{first}");
    let second = text
        .chapter("OPS/ch2.xhtml")
        .map(ChapterText::text)
        .unwrap_or_default();
    assert!(!second.contains("BOOKMOBI"), "{second}");
}
