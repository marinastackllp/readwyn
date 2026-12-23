use ryn_fixtures::huff::huff_record;

use super::*;

const PHRASE: usize = 0x7FFF;
const OFFSETS: usize = 4096;

fn overlapping_cdic() -> Vec<u8> {
    let header = 16u32;
    let mut r = b"CDIC".to_vec();
    r.extend_from_slice(&header.to_be_bytes());
    r.extend_from_slice(&(OFFSETS as u32).to_be_bytes());
    r.extend_from_slice(&63u32.to_be_bytes());
    let phrase_at = (OFFSETS * 2) as u16;
    for _ in 0..OFFSETS {
        r.extend_from_slice(&phrase_at.to_be_bytes());
    }
    r.extend_from_slice(&(0x8000u16 | PHRASE as u16).to_be_bytes());
    r.extend_from_slice(&vec![b'p'; PHRASE]);
    r
}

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
    let cdic = overlapping_cdic();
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
