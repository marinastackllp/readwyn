use super::tests::{cdic_record, huff_record, pack};
use super::*;

/// The largest phrase that a CDIC record can hold (15 bits of length).
const PHRASE: usize = 0x7FFF;
/// The codes of the packed phrase 1, each of which selects phrase 0.
const INNER_CODES: usize = 1024;
/// The codes of the text record, each of which selects phrase 1.
const OUTER_CODES: usize = 2;
/// A generous limit for one text record: a MOBI text record holds a few kilobytes.
const LIMIT: usize = 16 << 20;

/// Phrase 0 is 32,767 final bytes. Phrase 1 is packed: 1,024 codes of phrase 0, so it
/// unpacks to about 32 MiB. The text record is 2 bytes: two codes of phrase 1, so it
/// asks for about 64 MiB. With 32,767 codes in phrase 1 and a text record of 64 KiB, the
/// same file asks for terabytes. The decoder must refuse output past a limit instead of
/// allocating it.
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
