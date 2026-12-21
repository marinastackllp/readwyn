//! A UTF-16 book read as Windows-1252: a MOBI header with the
//! encoding field 1200 (UTF-16) and UTF-16LE values. Read as Windows-1252, each second
//! character is U+0000 and a byte order mark becomes "ÿþ".

use super::*;

fn header(encoding: u32) -> Header {
    Header {
        mobi: Some(MobiHeader {
            encoding,
            ..MobiHeader::default()
        }),
        ..Header::default()
    }
}

fn utf16le(text: &str) -> Vec<u8> {
    text.encode_utf16().flat_map(u16::to_le_bytes).collect()
}

#[test]
fn sec_a_utf16_value_reads_as_utf16() {
    let header = header(ENCODING_UTF16LE);
    assert_eq!(header.decode(&utf16le("Zoo Book")), "Zoo Book");
    // A byte order mark gives the order, and it is no character of the value.
    let mut author = vec![0xFF, 0xFE];
    author.extend(utf16le("Zoo Author"));
    assert_eq!(header.decode(&author), "Zoo Author");
    let mut big = vec![0xFE, 0xFF];
    big.extend("Zoo".encode_utf16().flat_map(u16::to_be_bytes));
    assert_eq!(header.decode(&big), "Zoo");
    let be: Vec<u8> = "Zoo".encode_utf16().flat_map(u16::to_be_bytes).collect();
    assert_eq!(self::header(ENCODING_UTF16BE).decode(&be), "Zoo");
}

#[test]
fn a_utf16_value_with_an_odd_byte_or_a_lone_surrogate_still_reads() {
    let header = header(ENCODING_UTF16LE);
    let mut odd = utf16le("ab");
    odd.push(b'c');
    assert_eq!(header.decode(&odd), "ab");
    assert_eq!(header.decode(&[0x00, 0xD8, b'a', 0]), "\u{FFFD}a");
}

#[test]
fn the_other_encodings_keep_their_rules() {
    assert_eq!(header(ENCODING_UTF8).decode("Zoë".as_bytes()), "Zoë");
    assert_eq!(header(1252).decode(b"Zo\xEB"), "Zoë");
    assert_eq!(Header::default().decode(b"Zo\xEB"), "Zoë");
}
