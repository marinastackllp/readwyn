//! The lookups of a book to merge or split take a map, not a walk of the manifest
//! (`docs/security.md`): a book of 50,000 chapters reads and finds each item in linear
//! time.

use super::*;

use std::io::Write;
use std::time::Duration;

/// An EPUB 3 of `chapters` chapters `c{i}.xhtml`, each in the spine.
fn many_chapters(chapters: usize) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    zip.start_file("META-INF/container.xml", stored).unwrap();
    zip.write_all(
        b"<container><rootfiles><rootfile full-path=\"content.opf\" \
          media-type=\"application/oebps-package+xml\"/></rootfiles></container>",
    )
    .unwrap();
    let mut manifest = String::new();
    let mut spine = String::new();
    for i in 0..chapters {
        manifest.push_str(&format!(
            "<item id=\"c{i}\" href=\"c{i}.xhtml\" media-type=\"application/xhtml+xml\"/>"
        ));
        spine.push_str(&format!("<itemref idref=\"c{i}\"/>"));
        zip.start_file(format!("c{i}.xhtml"), stored).unwrap();
        zip.write_all(b"<html><body><p>x</p></body></html>")
            .unwrap();
    }
    zip.start_file("content.opf", stored).unwrap();
    write!(
        zip,
        "<package version=\"3.0\"><metadata/><manifest>{manifest}</manifest><spine>{spine}</spine></package>"
    )
    .unwrap();
    zip.finish().unwrap().into_inner()
}

#[test]
fn a_book_of_many_chapters_finds_each_item_in_linear_time() {
    let chapters = 50_000;
    let epub = many_chapters(chapters);
    // The CPU time (`ryn_test_rules::cpu`): a run under nextest took 3.7 s (2026-12-18), so
    // the budget is about ten times that.
    let counts = ryn_test_rules::cpu::within(
        Duration::from_secs(40),
        "the lookups of 50,000 chapters",
        move || {
            let source = Source::read(&epub).unwrap();
            let mut found = 0;
            for i in 0..chapters {
                let id = format!("c{i}");
                let at = source.item_at(&format!("C{i}.XHTML"));
                if at.is_some_and(|item| item.id == id) && source.position(&id) == Some(i) {
                    found += 1;
                }
            }
            (source.spine.len(), source.spine_items().len(), found)
        },
    );
    assert_eq!(counts, (chapters, chapters, chapters));
}
