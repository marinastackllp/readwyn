use ryn_fixtures::huff::{cdic_record, huff_record, pack};

use super::*;

const PHRASE: usize = 0x7FFF;
const INNER_CODES: usize = 1024;
const OUTER_CODES: usize = 2;
const LIMIT: usize = 16 << 20;

#[test]
fn sec_huff_output_of_one_text_record_is_bounded() {
    let leaf = vec![b'x'; PHRASE];
    let inner = pack(&vec![0usize; INNER_CODES], 8);
    assert_eq!(inner.len(), INNER_CODES);
    let cdic = cdic_record(&[(leaf.as_slice(), true), (inner.as_slice(), false)]);
    let huff = Huff::new(&[&huff_record(8), &cdic]).unwrap();
    let text = pack(&[1usize; OUTER_CODES], 8);
    assert_eq!(text.len(), OUTER_CODES);
    match huff.decompress(&text) {
        Err(_) => {}
        Ok(out) => assert!(
            out.len() <= LIMIT,
            "a text record of {} bytes expanded to {} bytes (the CDIC record has {} bytes)",
            text.len(),
            out.len(),
            cdic.len()
        ),
    }
}
