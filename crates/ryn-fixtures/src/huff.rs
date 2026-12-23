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

pub fn cdic_record_of_one_phrase(phrase: &[u8], done: bool, offsets: u16) -> Vec<u8> {
    let mut r = b"CDIC".to_vec();
    r.extend_from_slice(&16u32.to_be_bytes());
    r.extend_from_slice(&u32::from(offsets).to_be_bytes());
    r.extend_from_slice(&16u32.to_be_bytes());
    for _ in 0..offsets {
        r.extend_from_slice(&(offsets * 2).to_be_bytes());
    }
    let head = phrase.len() as u16 | if done { 0x8000 } else { 0 };
    r.extend_from_slice(&head.to_be_bytes());
    r.extend_from_slice(phrase);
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
