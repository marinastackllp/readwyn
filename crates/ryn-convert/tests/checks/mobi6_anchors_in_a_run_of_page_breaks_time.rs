//! The MOBI 6 converter places the anchors of a run of page breaks in linear time: an
//! offset before the last place shares that place, as in the KF8 converter
//! (`docs/security.md`). A book with a long run of blank pages and a link to each one
//! converts in time.

use std::time::Duration;

const NO_INDEX: u32 = u32::MAX;

/// The page breaks of the run, and the links (one to each page break).
const BREAKS: usize = 70_000;

fn mobi_database(records: &[Vec<u8>]) -> Vec<u8> {
    let mut out = vec![0u8; 78];
    out[..4].copy_from_slice(b"Runs");
    out[60..68].copy_from_slice(b"BOOKMOBI");
    out[76..78].copy_from_slice(&(records.len() as u16).to_be_bytes());
    let mut offset = 78 + records.len() * 8 + 2;
    for (index, record) in records.iter().enumerate() {
        out.extend_from_slice(&(offset as u32).to_be_bytes());
        out.extend_from_slice(&((index as u32) * 2).to_be_bytes());
        offset += record.len();
    }
    out.extend_from_slice(&[0, 0]);
    for record in records {
        out.extend_from_slice(record);
    }
    out
}

/// Record 0 of a MOBI 6 book: no compression, UTF-8, one text record of `text_length`
/// bytes, no EXTH, no images, no NCX index. The MOBI header is 232 bytes long, as in the
/// MOBI 6 books of `corpus/mobi6/`.
fn mobi6_record0(text_length: u32) -> Vec<u8> {
    let length = 232usize;
    let mut r = vec![0u8; 16 + length];
    // Compression 1: none.
    r[0..2].copy_from_slice(&1u16.to_be_bytes());
    r[4..8].copy_from_slice(&text_length.to_be_bytes());
    // One text record.
    r[8..10].copy_from_slice(&1u16.to_be_bytes());
    r[10..12].copy_from_slice(&4096u16.to_be_bytes());
    r[16..20].copy_from_slice(b"MOBI");
    r[20..24].copy_from_slice(&(length as u32).to_be_bytes());
    // MOBI type 2 (a book), UTF-8, version 6.
    r[0x18..0x1C].copy_from_slice(&2u32.to_be_bytes());
    r[0x1C..0x20].copy_from_slice(&65001u32.to_be_bytes());
    r[0x24..0x28].copy_from_slice(&6u32.to_be_bytes());
    for at in [0x50usize, 0x54, 0x58, 0x6C, 0x70, 0xA8, 0xC0, 0xC4, 0xF4] {
        r[at..at + 4].copy_from_slice(&NO_INDEX.to_be_bytes());
    }
    r
}

/// The text: a run of `BREAKS` page breaks (16 bytes each, from offset 0), then a list
/// with a link (`filepos`) to the start of each page break, as a table of contents of
/// blank pages would have.
fn book() -> Vec<u8> {
    let tag = "<mbp:pagebreak/>";
    assert_eq!(tag.len(), 16);
    let mut text = tag.repeat(BREAKS);
    text.push_str("<p>Contents</p>");
    for i in 0..BREAKS {
        text.push_str(&format!("<p><a filepos={:010}>{i}</a></p>", i * tag.len()));
    }
    let text = text.into_bytes();
    mobi_database(&[mobi6_record0(text.len() as u32), text])
}

#[test]
fn sec_anchors_in_a_long_run_of_page_breaks_end_in_time() {
    let file = book();
    assert!(file.len() < 8 * 1024 * 1024, "the book is a few MB");
    assert!(
        matches!(
            ryn_convert::classify(&file),
            Ok(ryn_convert::SourceKind::Mobi(6))
        ),
        "the file is a MOBI 6 book"
    );

    // The test measures the time only: the result of the conversion does not matter. A
    // work over the budget is `mobi6::insert_anchors` that walks the rest of the run for
    // each target (quadratic time). A run under nextest took 8.5 s of CPU time
    // (2026-12-18), so the budget is about ten times that.
    let _ = ryn_test_rules::cpu::within(
        Duration::from_secs(85),
        &format!(
            "the conversion of a MOBI 6 book of a few MB with {BREAKS} page breaks in a run \
             and a link to each"
        ),
        move || ryn_convert::convert(&file).map(|_| ()),
    );
}
