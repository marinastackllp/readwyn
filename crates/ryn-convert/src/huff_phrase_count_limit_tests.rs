//! A hostile HUFF phrase table: one `CDIC` record names millions of
//! phrases, each at offset 0. The decoder kept an entry for each phrase, about 24 bytes
//! for each 2 bytes of the file.

use super::*;
use crate::huff::tests::huff_record;

/// A `CDIC` record with a header of 16 bytes that names `count` phrases (2^`bits` in the
/// record), each at offset 0: the empty compressed phrase at the start of the offsets.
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
    // 2^21 phrases: 4 MiB of offsets.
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
