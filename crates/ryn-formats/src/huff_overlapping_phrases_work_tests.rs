use ryn_fixtures::huff::{cdic_record, cdic_record_of_one_phrase, huff_record, pack};

use super::*;

const PHRASE: usize = 0x7FFF;
const OFFSETS: u16 = 1024;

#[test]
fn sec_huff_overlapping_cdic_phrases_do_not_multiply_work() {
    let empty = cdic_record(&[(b"", true)]);
    let codes = pack(&vec![0; PHRASE * 8 / 12], 12);
    let overlapping = cdic_record_of_one_phrase(&codes, false, OFFSETS);
    let unpack = |phrases: &[usize]| {
        let huff = Huff::new(&[&huff_record(12), &empty, &overlapping]).unwrap();
        huff.packed.set(MAX_PACKED_PHRASES - 3 * PHRASE);
        huff.decompress(&pack(phrases, 12)).map(|text| text.len())
    };
    assert_eq!(unpack(&[1, 2]).unwrap(), 0);
    assert!(unpack(&[1, 2, 3, 4]).is_err());
}
