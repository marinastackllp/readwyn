use ryn_fixtures::huff::{cdic_record, huff_record, pack};

use super::*;
use crate::mobi::COMPRESSION_HUFF;
use crate::mobi::tests::record0;
use crate::pdb::tests::pdb;

fn huff_book(records: usize) -> Vec<u8> {
    let huff_at = records as u32 + 1;
    let r0 = record0(
        COMPRESSION_HUFF,
        0,
        records as u16,
        &[(0x70, huff_at), (0x74, 2)],
        &[],
    );
    let phrase = vec![b'a'; 0x7FFF];
    let mut all = vec![r0];
    all.extend(std::iter::repeat_n(pack(&[0; 32], 8), records));
    all.push(huff_record(8));
    all.push(cdic_record(&[(&phrase, true)]));
    pdb("Zoo Book", b"BOOKMOBI", &all)
}

#[test]
fn sec_the_text_of_a_device_book_has_a_lower_limit() {
    let records = MAX_DEVICE_TEXT / 1_048_544 + 1;
    assert!(mobi_text(&huff_book(records)).is_err());
}

#[test]
fn a_device_book_within_the_limit_gives_its_text() {
    let text = mobi_text(&huff_book(2)).unwrap();
    assert_eq!(text.text.len(), 2 * 1_048_544);
}
