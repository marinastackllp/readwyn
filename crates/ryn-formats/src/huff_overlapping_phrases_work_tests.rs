use ryn_fixtures::huff::{cdic_record, cdic_record_of_one_phrase, huff_record, pack};

use super::*;

const PHRASE: usize = 0x7FFF;
const OFFSETS: u16 = 1024;

#[test]
fn sec_huff_overlapping_cdic_phrases_do_not_multiply_work() {
    let empty = cdic_record(&[(b"", true)]);
    let codes = pack(&vec![0; PHRASE * 8 / 12], 12);
    let overlapping = cdic_record_of_one_phrase(&codes, false, OFFSETS);
    let huff = Huff::new(&[&huff_record(12), &empty, &overlapping]).unwrap();
    let every_phrase: Vec<usize> = (1..usize::from(OFFSETS)).collect();
    let text = pack(&every_phrase, 12);
    assert!(
        huff.decompress(&text).is_err(),
        "a text record of {} bytes unpacked {} bytes of phrases from a CDIC record of {} bytes",
        text.len(),
        codes.len() * every_phrase.len(),
        overlapping.len()
    );
}
