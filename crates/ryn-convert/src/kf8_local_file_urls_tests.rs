//! `file:` URLs in the style sheets of a KF8 book. A check for `://` took
//! `file:///etc/passwd` for a remote resource, so the converted book kept it in its CSS
//! flow and in the `style` element of a chapter.

use std::collections::HashSet;

use super::*;
use crate::indx::tests::{TestEntry, index_records};
use crate::mobi::tests::record0;
use crate::pdb::{Pdb, tests::pdb};

#[test]
fn sec_a_file_url_is_neither_external_nor_a_file_of_the_book() {
    let known = HashSet::from(["OEBPS/images/image00001.png".to_owned()]);
    for url in [
        "file:///etc/passwd",
        "file://localhost/etc/shadow",
        " FILE:///etc/hosts",
        "smb://server/share/a.ttf",
        "file:etc/passwd",
    ] {
        assert!(
            !exists_from("OEBPS/styles/", url, &known),
            "the converter keeps {url:?}"
        );
    }
    for url in [
        "data:font/ttf;base64,AAAA",
        "https://example.invalid/a.woff",
        "http://example.invalid/a.png",
        "../images/image00001.png",
    ] {
        assert!(
            exists_from("OEBPS/styles/", url, &known),
            "the converter drops {url:?}"
        );
    }
}

/// A KF8 book whose flow 0 is `part` and whose flow 1 is the style sheet `css`.
fn book_with_css(part: &[u8], css: &[u8]) -> Vec<u8> {
    let mut text = part.to_vec();
    text.extend_from_slice(css);
    let mut fdst = b"FDST".to_vec();
    fdst.extend_from_slice(&12u32.to_be_bytes());
    fdst.extend_from_slice(&2u32.to_be_bytes());
    for (start, end) in [(0, part.len()), (part.len(), text.len())] {
        fdst.extend_from_slice(&(start as u32).to_be_bytes());
        fdst.extend_from_slice(&(end as u32).to_be_bytes());
    }
    let skeletons: Vec<TestEntry<'_>> =
        vec![("", vec![(1, vec![0]), (6, vec![0, part.len() as u64])])];
    let mut records = vec![Vec::new(), text.clone()];
    records.extend(index_records(
        &[(1, 1, 0x01), (6, 2, 0x02)],
        &skeletons,
        &[],
    ));
    let fdst_record = records.len() as u32;
    records.push(fdst);
    let fields: Vec<(usize, u32)> = vec![(0x24, 8), (0xFC, 2), (0xC0, fdst_record)];
    records[0] = record0(1, text.len(), 1, &fields, &[]);
    pdb("Zoo Book", b"BOOKMOBI", &records)
}

#[test]
fn sec_file_urls_leave_the_style_sheets_of_a_converted_kf8_book() {
    let part = b"<html><head><title>Zoo</title>\
        <link rel=\"stylesheet\" type=\"text/css\" href=\"kindle:flow:0001?mime=text/css\"/>\
        <style>p { background: url(file:///etc/hosts); }</style></head>\
        <body><p>Zoo text.</p><p><img src=\"file:///etc/passwd\" alt=\"\"/></p></body></html>";
    let css = b"@font-face { font-family: \"Zl\"; src: url(file:///etc/passwd); } \
        body { background: url(file:///etc/passwd); } \
        p { background-image: url(\"file://localhost/etc/shadow\"); }";
    let data = book_with_css(part, css);
    let pdb = Pdb::parse(&data).unwrap();
    let section = Section::new(&pdb, 0, pdb.record_count()).unwrap();
    let book = convert(&section, &data).unwrap();
    assert!(
        book.resources.iter().any(|r| r.path.ends_with(".css")),
        "the book has no style sheet, so the test proves nothing"
    );
    for resource in &book.resources {
        let text = String::from_utf8_lossy(&resource.bytes);
        assert!(
            !text.to_ascii_lowercase().contains("file:"),
            "{} keeps a file URL: {text}",
            resource.path
        );
    }
    for chapter in &book.chapters {
        for style in &chapter.doc.styles {
            assert!(
                !style.to_ascii_lowercase().contains("file:"),
                "{} keeps a file URL: {style}",
                chapter.path
            );
        }
    }
}
