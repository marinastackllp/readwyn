use ryn_fixtures::huff::huff_record;

use super::*;

fn cdic_of_empty_phrases(count: u32, bits: u32) -> Vec<u8> {
    let mut r = b"CDIC".to_vec();
    r.extend(16u32.to_be_bytes());
    r.extend(count.to_be_bytes());
    r.extend(bits.to_be_bytes());
    r.extend(vec![0u8; count as usize * 2]);
    r
}

#[test]
fn sec_a_dictionary_of_too_many_phrases_is_refused() {
    let cdic = cdic_of_empty_phrases(1 << 21, 21);
    let huff = huff_record(8);
    assert!(Huff::new(&[&huff, &cdic]).is_err());
}

#[test]
fn a_dictionary_of_some_phrases_still_reads() {
    let cdic = cdic_of_empty_phrases(1 << 12, 12);
    let huff = huff_record(8);
    assert!(Huff::new(&[&huff, &cdic]).is_ok());
}
