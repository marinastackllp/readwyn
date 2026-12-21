//! The cleaner of the converter keeps the whitespace after a run of list items without a
//! list outside the new list, in one move: a MOBI 6 book with an orphan `<li>` and very
//! many whitespace nodes after it converts in linear time (`docs/security.md`).

use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Duration;

const NO_INDEX: u32 = u32::MAX;

/// The whitespace text nodes after the orphan list item. A comment between two spaces
/// ends a text node, so each ` <!---->` gives one text node of one space.
const BLANKS: usize = 200_000;

fn mobi_database(records: &[Vec<u8>]) -> Vec<u8> {
    let mut out = vec![0u8; 78];
    out[..4].copy_from_slice(b"Tail");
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

/// Tag soup: a list item without a list, then many spaces separated by comments.
fn book() -> Vec<u8> {
    let mut text = String::from("<p>Notes</p><li>first note</li>");
    text.push_str(&" <!---->".repeat(BLANKS));
    text.push_str("<p>The end</p>");
    let text = text.into_bytes();
    mobi_database(&[mobi6_record0(text.len() as u32), text])
}

#[test]
fn sec_whitespace_after_an_orphan_list_item_converts_in_time() {
    let file = book();
    assert!(file.len() < 2 * 1024 * 1024, "the book is under 2 MB");
    assert!(
        matches!(
            ryn_convert::classify(&file),
            Ok(ryn_convert::SourceKind::Mobi(6))
        ),
        "the file is a MOBI 6 book"
    );

    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(
            ryn_convert::convert(&file)
                .map(|_| ())
                .map_err(|e| e.to_string()),
        );
    });
    match rx.recv_timeout(Duration::from_secs(40)) {
        Ok(_) => {}
        Err(RecvTimeoutError::Timeout) => panic!(
            "the conversion of a MOBI 6 book of under 2 MB with an orphan <li> and \
             {BLANKS} whitespace nodes after it did not end in 40 s: the cleaner moves each \
             trailing whitespace node to the front of a vector (quadratic time)"
        ),
        Err(RecvTimeoutError::Disconnected) => panic!("the conversion thread panicked"),
    }
}
