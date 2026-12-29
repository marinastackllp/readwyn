use ryn_fixtures::huff::{cdic_record, huff_record, pack};

use super::*;

const PHRASE: usize = 0x7FFF;

#[test]
fn sec_huff_output_of_one_text_record_is_bounded() {
    let leaf = vec![b'x'; PHRASE];
    let many = pack(&vec![0; MAX_RECORD_OUTPUT / PHRASE + 1], 8);
    let fan: Vec<Vec<u8>> = (0..5).map(|below| pack(&[below; 16], 8)).collect();
    let mut nested: Vec<(&[u8], bool)> = vec![(&leaf[..64], true)];
    nested.extend(fan.iter().map(|phrase| (phrase.as_slice(), false)));
    for (case, phrases, text) in [
        ("many phrases", vec![(&leaf[..], true)], many.clone()),
        (
            "a phrase of many phrases",
            vec![(&leaf[..], true), (&many[..], false)],
            pack(&[1], 8),
        ),
        ("five levels of 16 phrases", nested, pack(&[5], 8)),
    ] {
        let huff = Huff::new(&[&huff_record(8), &cdic_record(&phrases)]).unwrap();
        assert!(huff.decompress(&text).is_err(), "{case}");
    }
}
