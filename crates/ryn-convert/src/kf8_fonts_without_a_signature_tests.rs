//! A `FONT` record whose data is no font:
//! eight records of a small zlib stream that inflates to 64 MiB of zeros each. The book
//! keeps four of them as fonts within `MAX_FONTS_TOTAL` (256 MiB), and none of them is a
//! font. The decoder must see that the data is no font from its first bytes, so that a
//! record of zeros costs a few inflated bytes and the book keeps no fake font.

use std::io::Write;

use super::*;
use crate::mobi::tests::record0;
use crate::pdb::{Pdb, tests::pdb};

/// A compressed `FONT` record (flags 1, no key) with the zlib stream `stream`.
fn compressed_record(declared: u32, stream: &[u8]) -> Vec<u8> {
    let mut record = b"FONT".to_vec();
    record.extend_from_slice(&declared.to_be_bytes()); // the size of the font
    record.extend_from_slice(&1u32.to_be_bytes()); // the flags: compressed
    record.extend_from_slice(&24u32.to_be_bytes()); // the offset of the data
    record.extend_from_slice(&0u32.to_be_bytes()); // the length of the key
    record.extend_from_slice(&24u32.to_be_bytes()); // the offset of the key
    record.extend_from_slice(stream);
    record
}

/// A zlib stream of `len` zero bytes.
fn zeros_stream(len: usize) -> Vec<u8> {
    let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::best());
    let chunk = vec![0u8; 1 << 20];
    let mut left = len;
    while left > 0 {
        let n = left.min(chunk.len());
        z.write_all(&chunk[..n]).unwrap();
        left -= n;
    }
    z.finish().unwrap()
}

/// Builds a KF8 book whose resources, from record 2, are `resources`.
fn book_with_resources(resources: &[Vec<u8>]) -> Vec<u8> {
    let text = b"<html><body><p>Zoo text.</p></body></html>";
    let fields: Vec<(usize, u32)> = vec![(0x24, 8), (0x6C, 2)];
    let mut records = vec![Vec::new(), text.to_vec()];
    records.extend(resources.iter().cloned());
    records[0] = record0(1, text.len(), 1, &fields, &[]);
    pdb("Font Flood", b"BOOKMOBI", &records)
}

#[test]
fn sec_a_font_record_of_zeros_stops_after_its_first_bytes() {
    let record = compressed_record(64 << 20, &zeros_stream(64 << 20));
    match decode_font_within(&record, MAX_FONT) {
        Ok(font) => panic!(
            "a record of 64 MiB of zeros gave a font of {} bytes",
            font.len()
        ),
        Err(inflated) => assert!(
            inflated <= 64,
            "the decoder inflated {inflated} bytes of a record that is no font"
        ),
    }
}

#[test]
fn sec_the_fonts_of_a_book_keep_no_record_that_is_no_font() {
    let stream = zeros_stream(64 << 20);
    let records: Vec<Vec<u8>> = (0..8)
        .map(|_| compressed_record(64 << 20, &stream))
        .collect();
    let data = book_with_resources(&records);
    let pdb = Pdb::parse(&data).unwrap();
    let section = Section::new(&pdb, 0, pdb.record_count()).unwrap();
    let fonts: usize = resource_files(&section)
        .iter()
        .map(|(_, file)| match file {
            ResourceFile::Font(bytes) => bytes.len(),
            ResourceFile::Image(_) => 0,
        })
        .sum();
    assert_eq!(
        fonts, 0,
        "the book kept {fonts} bytes of fonts made of zeros"
    );
}

#[test]
fn a_plain_record_without_a_font_signature_is_no_font() {
    let mut record = b"FONT".to_vec();
    record.extend_from_slice(&4u32.to_be_bytes());
    record.extend_from_slice(&0u32.to_be_bytes()); // the flags: none
    record.extend_from_slice(&24u32.to_be_bytes());
    record.extend_from_slice(&0u32.to_be_bytes());
    record.extend_from_slice(&0u32.to_be_bytes());
    record.extend_from_slice(b"abcd");
    assert_eq!(decode_font_within(&record, MAX_FONT), Err(0));
}

#[test]
fn a_compressed_font_with_a_signature_is_kept() {
    for signature in [&b"OTTO"[..], b"true", b"wOFF", b"wOF2", &[0, 1, 0, 0]] {
        let mut font = signature.to_vec();
        font.extend_from_slice(&[9u8; 300]);
        let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
        z.write_all(&font).unwrap();
        let record = compressed_record(font.len() as u32, &z.finish().unwrap());
        assert_eq!(decode_font_within(&record, MAX_FONT), Ok(font));
    }
}
