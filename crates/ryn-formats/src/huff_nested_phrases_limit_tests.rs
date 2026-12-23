use ryn_fixtures::huff::{cdic_record, huff_record, pack};

use super::*;

const LEVELS: usize = 5;
const FAN_OUT: usize = 16;
const LEAF: usize = 64;

#[test]
fn fuzz_nested_phrases_cannot_expand_without_a_limit() {
    let leaf = vec![b'x'; LEAF];
    let nested: Vec<Vec<u8>> = (1..=LEVELS).map(|k| pack(&[k - 1; FAN_OUT], 8)).collect();
    let mut phrases: Vec<(&[u8], bool)> = vec![(leaf.as_slice(), true)];
    for p in &nested {
        phrases.push((p.as_slice(), false));
    }
    let cdic = cdic_record(&phrases);
    let huff = Huff::new(&[&huff_record(8), &cdic]).unwrap();
    let text = pack(&[LEVELS], 8);
    assert_eq!(text.len(), 1);
    match huff.decompress(&text) {
        Err(_) => {}
        Ok(out) => assert!(
            out.len() <= 16 << 20,
            "a text record of {} byte expanded to {} bytes",
            text.len(),
            out.len()
        ),
    }
}
