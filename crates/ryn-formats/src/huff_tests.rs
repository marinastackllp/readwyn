use ryn_fixtures::huff::{cdic_record, huff_record, pack};

use super::*;

#[test]
fn eight_bit_codes_select_final_phrases() {
    let cdic = cdic_record(&[(b"Hello", true), (b", ", true), (b"world", true)]);
    let huff = Huff::new(&[&huff_record(8), &cdic]).unwrap();
    assert_eq!(
        huff.decompress(&pack(&[0, 1, 2, 1, 0], 8)).unwrap(),
        b"Hello, world, Hello"
    );
}

#[test]
fn longer_codes_use_the_base_table() {
    let cdic = cdic_record(&[(b"a", true), (b"b", true), (b"c", true)]);
    let huff = Huff::new(&[&huff_record(12), &cdic]).unwrap();
    assert_eq!(huff.decompress(&pack(&[2, 0, 1], 12)).unwrap(), b"cab");
}

#[test]
fn a_compressed_phrase_is_unpacked_once() {
    let inner = pack(&[0, 1], 8);
    let cdic = cdic_record(&[(b"ab", true), (b"cd", true), (&inner, false)]);
    let huff = Huff::new(&[&huff_record(8), &cdic]).unwrap();
    assert_eq!(
        huff.decompress(&pack(&[2, 2, 1], 8)).unwrap(),
        b"abcdabcdcd"
    );
}

#[test]
fn a_phrase_that_refers_to_itself_is_corrupt() {
    let itself = pack(&[0], 8);
    let cdic = cdic_record(&[(&itself, false)]);
    let huff = Huff::new(&[&huff_record(8), &cdic]).unwrap();
    assert!(huff.decompress(&pack(&[0], 8)).is_err());
    let cdic = cdic_record(&[(b"x", true)]);
    let huff = Huff::new(&[&huff_record(8), &cdic]).unwrap();
    assert!(huff.decompress(&pack(&[5], 8)).is_err());
    assert!(Huff::new(&[b"nope"]).is_err());
}
