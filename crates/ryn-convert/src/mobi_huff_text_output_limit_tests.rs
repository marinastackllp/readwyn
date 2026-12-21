use super::*;
use crate::huff::tests::{cdic_record, huff_record, pack};
use crate::pdb::{Pdb, tests::pdb};

/// A HUFF book with one text record. Phrase 0 holds the final bytes `p0`. Phrase 1 is
/// compressed: `codes` 8-bit codes that each select phrase 0. The one text record is
/// one code that selects phrase 1. The text is `p0` repeated `codes` times.
fn bomb(p0: &[u8], codes: usize, text_length: usize) -> Vec<u8> {
    let p1 = pack(&vec![0usize; codes], 8);
    let mut cdic0 = cdic_record(&[(p0, true)]);
    let mut cdic1 = cdic_record(&[(&p1, false)]);
    // The total count of phrases of the dictionary: 2, in each CDIC record. Each record
    // holds 2^0 = 1 phrase (bit count 0), so that the reader takes one phrase from each
    // record and does not read a second phrase offset that record 0 does not have.
    cdic0[8..12].copy_from_slice(&2u32.to_be_bytes());
    cdic1[8..12].copy_from_slice(&2u32.to_be_bytes());
    cdic0[12..16].copy_from_slice(&0u32.to_be_bytes());
    cdic1[12..16].copy_from_slice(&0u32.to_be_bytes());
    // Record 2 is the HUFF record; records 2 to 4 are the HUFF and the CDIC records.
    let r0 = record0_for_huff(text_length);
    let text = pack(&[1], 8);
    pdb(
        "S040",
        b"BOOKMOBI",
        &[r0, text, huff_record(8), cdic0, cdic1],
    )
}

fn record0_for_huff(text_length: usize) -> Vec<u8> {
    crate::mobi::tests::record0(
        COMPRESSION_HUFF,
        text_length,
        1,
        &[(0x70, 2), (0x74, 3)],
        &[],
    )
}

/// One text record of 1 byte (a book of one record of 4,096 bytes) expands to
/// 4,096 x 32,767 bytes = 128 MiB. With phrase levels nested deeper, the same few KB ask
/// for terabytes and the process aborts. A safe `Section::text` refuses the book, or
/// stops at a bound: here the text of one text record must not exceed 64 MiB.
#[test]
fn sec_huff_text_output_is_bounded() {
    // The construction is right: a small nested phrase gives its text.
    let small = bomb(b"ab", 2, 4);
    let small_pdb = Pdb::parse(&small).unwrap();
    let section = Section::new(&small_pdb, 0, small_pdb.record_count()).unwrap();
    assert_eq!(section.text().unwrap(), b"abab");

    const LIMIT: usize = 64 << 20;
    let p0 = vec![b'x'; 0x7FFF];
    let data = bomb(&p0, 4096, 0);
    assert!(data.len() < 64 * 1024, "the bomb is {} bytes", data.len());
    let pdb = Pdb::parse(&data).unwrap();
    let section = Section::new(&pdb, 0, pdb.record_count()).unwrap();
    match section.text() {
        Err(_) => {}
        Ok(text) => assert!(
            text.len() <= LIMIT,
            "a book of {} bytes with one text record of 1 byte decompressed to {} bytes",
            data.len(),
            text.len()
        ),
    }
}
