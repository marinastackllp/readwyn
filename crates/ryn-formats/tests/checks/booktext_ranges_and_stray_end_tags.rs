use std::io::Write;
use std::ops::Range;

use ryn_formats::{BookText, ChapterText, carry_range};

#[test]
fn fuzz_carry_range_rejects_a_reversed_range() {
    let from = ChapterText::parse("<p>abcdefghij</p>");
    let to = ChapterText::parse("<p>abc</p>");
    assert_eq!(carry_range(&from, &to, Range { start: 10, end: 4 }), None);
}

fn two_chapter_book() -> tempfile::NamedTempFile {
    let file = tempfile::NamedTempFile::new().unwrap();
    let mut zip = zip::ZipWriter::new(file.reopen().unwrap());
    let options = zip::write::SimpleFileOptions::default();
    let files: [(&str, &str); 4] = [
        (
            "META-INF/container.xml",
            "<container><rootfiles><rootfile full-path=\"OPS/content.opf\" \
             media-type=\"application/oebps-package+xml\"/></rootfiles></container>",
        ),
        (
            "OPS/content.opf",
            "<package><manifest>\
             <item id=\"a\" href=\"a.xhtml\" media-type=\"application/xhtml+xml\"/>\
             <item id=\"b\" href=\"b.xhtml\" media-type=\"application/xhtml+xml\"/>\
             </manifest><spine><itemref idref=\"a\"/><itemref idref=\"b\"/></spine></package>",
        ),
        (
            "OPS/a.xhtml",
            "<html><body><p>The first chapter.</p></body></html>",
        ),
        (
            "OPS/b.xhtml",
            "<html><body><p>The second chapter.</p></body></html>",
        ),
    ];
    for (name, content) in files {
        zip.start_file(name, options).unwrap();
        zip.write_all(content.as_bytes()).unwrap();
    }
    zip.finish().unwrap();
    file
}

#[test]
fn fuzz_location_with_a_huge_position_does_not_overflow() {
    let file = two_chapter_book();
    let book = BookText::open(file.path()).unwrap();
    let location = book.location("OPS/b.xhtml", usize::MAX).unwrap();
    assert_eq!(location.position, 1.0);
}
