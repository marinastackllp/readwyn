use super::tests::{cdic_record, huff_record, pack};
use super::*;

const LEVELS: usize = 5;
/// The references of each nested phrase to the phrase one level down.
const FAN_OUT: usize = 16;
/// The bytes of the final phrase at the bottom.
const LEAF: usize = 64;

/// Nested phrases multiply: phrase `k` names phrase `k - 1` sixteen times, so one code of
/// a text record of 1 byte expands to 64 * 16^5 bytes (64 MiB), from a CDIC record of
/// about 200 bytes. A phrase can hold 32,767 bytes and the nesting can be 32 levels deep,
/// so a small record can ask for far more memory than the machine has. A text record of
/// a MOBI book holds a few kilobytes of text, so the decoder must refuse such output.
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
