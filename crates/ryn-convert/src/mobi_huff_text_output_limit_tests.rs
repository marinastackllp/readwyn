use ryn_fixtures::huff::{cdic_record, huff_record, pack};

use super::*;
use crate::pdb::{Pdb, tests::pdb};

fn bomb(p0: &[u8], codes: usize, text_length: usize) -> Vec<u8> {
    let p1 = pack(&vec![0usize; codes], 8);
    let mut cdic0 = cdic_record(&[(p0, true)]);
    let mut cdic1 = cdic_record(&[(&p1, false)]);
    cdic0[8..12].copy_from_slice(&2u32.to_be_bytes());
    cdic1[8..12].copy_from_slice(&2u32.to_be_bytes());
    cdic0[12..16].copy_from_slice(&0u32.to_be_bytes());
    cdic1[12..16].copy_from_slice(&0u32.to_be_bytes());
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

#[test]
fn sec_huff_text_output_is_bounded() {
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
