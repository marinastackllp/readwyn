use super::*;

/// A HUFF record whose codes all have `length` bits. Code `c` selects phrase
/// `2^length - 1 - c`. With `length` 8, the cache gives the final length; otherwise
/// the base table gives it.
pub fn huff_record(length: u32) -> Vec<u8> {
    let mut r = b"HUFF".to_vec();
    r.extend_from_slice(&24u32.to_be_bytes());
    r.extend_from_slice(&24u32.to_be_bytes());
    r.extend_from_slice(&(24u32 + 1024).to_be_bytes());
    r.extend_from_slice(&[0; 8]);
    let largest = (1u32 << length) - 1;
    for _ in 0..256 {
        let v = if length == 8 {
            8 | 0x80 | (largest << 8)
        } else {
            1
        };
        r.extend_from_slice(&v.to_be_bytes());
    }
    for l in 1..=32u32 {
        // Below `length`, the smallest code is out of reach, so the length grows.
        let (min, max) = if l < length {
            (1u32.checked_shl(l).unwrap_or(u32::MAX), 0)
        } else if l == length {
            (0, largest)
        } else {
            (0, 0)
        };
        r.extend_from_slice(&min.to_be_bytes());
        r.extend_from_slice(&max.to_be_bytes());
    }
    r
}

/// A CDIC record with these phrases. `true` marks final bytes.
pub fn cdic_record(phrases: &[(&[u8], bool)]) -> Vec<u8> {
    let mut r = b"CDIC".to_vec();
    r.extend_from_slice(&16u32.to_be_bytes());
    r.extend_from_slice(&(phrases.len() as u32).to_be_bytes());
    r.extend_from_slice(&16u32.to_be_bytes());
    let mut body = Vec::new();
    let mut offsets = Vec::new();
    let table = phrases.len() * 2;
    for (bytes, done) in phrases {
        offsets.push((table + body.len()) as u16);
        let head = bytes.len() as u16 | if *done { 0x8000 } else { 0 };
        body.extend_from_slice(&head.to_be_bytes());
        body.extend_from_slice(bytes);
    }
    for o in offsets {
        r.extend_from_slice(&o.to_be_bytes());
    }
    r.extend_from_slice(&body);
    r
}

pub fn pack(indexes: &[usize], length: u32) -> Vec<u8> {
    let mut bits: Vec<bool> = Vec::new();
    for &index in indexes {
        let code = (1u32 << length) - 1 - index as u32;
        for b in (0..length).rev() {
            bits.push(code >> b & 1 == 1);
        }
    }
    bits.chunks(8)
        .map(|chunk| {
            chunk
                .iter()
                .enumerate()
                .fold(0u8, |acc, (i, &b)| acc | (u8::from(b) << (7 - i)))
        })
        .collect()
}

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
    // Three 12-bit codes fill 36 bits; the 4 padding bits are not a code.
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
    // A code that names a missing phrase.
    let cdic = cdic_record(&[(b"x", true)]);
    let huff = Huff::new(&[&huff_record(8), &cdic]).unwrap();
    assert!(huff.decompress(&pack(&[5], 8)).is_err());
    assert!(Huff::new(&[b"nope"]).is_err());
}
