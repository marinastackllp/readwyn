use super::tests::huff_record;
use super::*;

/// The largest phrase that a CDIC record can hold (15 bits of length).
const PHRASE: usize = 0x7FFF;
/// The phrase offsets of the CDIC record. All of them point at the same phrase. A record
/// can hold 32,767 offsets (about 1 GiB of copies for each record); fewer keep the test
/// cheap.
const OFFSETS: usize = 4096;

/// A CDIC record with the bit count 63 and `OFFSETS` offsets that all point at one
/// final phrase of 32,767 bytes, right after the offset table.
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

/// The bytes that the dictionary keeps for its phrases: the copy of the CDIC records,
/// which the final and the packed phrases point into, and the unpacked phrases.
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

/// Phrases of a real CDIC record do not overlap, so the dictionary needs no more bytes
/// than its records hold. A record of about 41 KB must not make the dictionary keep
/// 134 MB (and a record of about 98 KB about 1 GB): `Huff::new` must refuse the record,
/// or keep the phrases without a copy for each offset.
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
