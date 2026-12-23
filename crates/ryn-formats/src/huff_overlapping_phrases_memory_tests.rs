use ryn_fixtures::huff::{cdic_record_of_one_phrase, huff_record};

use super::*;

const PHRASE: usize = 0x7FFF;
const OFFSETS: u16 = 4096;

fn stored_bytes(huff: &Huff) -> usize {
    huff.dictionary.len()
        + huff
            .phrases
            .borrow()
            .iter()
            .map(|p| match p {
                Phrase::Done(b) => b.len(),
                Phrase::Final(_) | Phrase::Packed(_) | Phrase::Busy => 0,
            })
            .sum::<usize>()
}

#[test]
fn sec_huff_overlapping_cdic_phrases_do_not_multiply_memory() {
    let cdic = cdic_record_of_one_phrase(&[b'p'; PHRASE], true, OFFSETS);
    let input = cdic.len();
    let limit = 4 * input;
    match Huff::new(&[&huff_record(8), &cdic]) {
        Err(_) => {}
        Ok(huff) => {
            let stored = stored_bytes(&huff);
            assert!(
                stored <= limit,
                "a CDIC record of {input} bytes made the dictionary keep {stored} bytes \
                 (limit {limit})"
            );
        }
    }
}
