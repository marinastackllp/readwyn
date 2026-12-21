#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_convert::fuzz_api::{Huff, Pdb};

// Input, in one of three forms:
// - A Palm database (a real MOBI file): the first `HUFF` record and the `CDIC` records
//   after it are the dictionary; every other record is a text record.
// - Mode byte % 3 == 1: a big-endian u16 length L, L bytes of text, then the HUFF record
//   and the CDIC records, split before each "CDIC".
// - Mode byte % 3 == 2: a code-length byte, a phrase-count byte, the phrases (one byte
//   with the final flag in bit 7 and the length in bits 0 to 6, then the bytes), then the
//   text. The target builds a valid HUFF record with codes of that length, so the fuzzer
//   reaches the decoder without guessing a table of 1,048 bytes.

/// A HUFF record whose codes all have `length` bits (1 to 31). Code `c` selects phrase
/// `2^length - 1 - c`.
fn huff_record(length: u32) -> Vec<u8> {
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

/// A CDIC record with these phrases. `true` marks final bytes.
fn cdic_record(phrases: &[(&[u8], bool)]) -> Vec<u8> {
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

fn run(records: &[&[u8]], texts: &[&[u8]]) {
    let Ok(huff) = Huff::new(records) else {
        return;
    };
    for text in texts.iter().take(16) {
        let _ = huff.decompress(text);
    }
    // A second pass reads the phrases that the first pass unpacked.
    if let Some(text) = texts.first() {
        let _ = huff.decompress(text);
    }
}

fn split_records(data: &[u8]) -> Vec<&[u8]> {
    let mut starts = vec![0usize];
    let mut i = 1;
    while i + 4 <= data.len() {
        if &data[i..i + 4] == b"CDIC" {
            starts.push(i);
            i += 4;
        } else {
            i += 1;
        }
    }
    let mut out = Vec::new();
    for (k, &start) in starts.iter().enumerate() {
        let end = starts.get(k + 1).copied().unwrap_or(data.len());
        out.push(&data[start..end]);
    }
    out
}

fuzz_target!(|data: &[u8]| {
    if let Ok(pdb) = Pdb::parse(data) {
        let records: Vec<&[u8]> = (0..pdb.record_count())
            .filter_map(|i| pdb.record(i))
            .collect();
        if let Some(first) = records.iter().position(|r| r.starts_with(b"HUFF")) {
            let mut end = first + 1;
            while end < records.len() && records[end].starts_with(b"CDIC") {
                end += 1;
            }
            let texts: Vec<&[u8]> = records[..first]
                .iter()
                .chain(records[end..].iter())
                .copied()
                .collect();
            run(&records[first..end], &texts);
            return;
        }
    }
    let Some((&mode, rest)) = data.split_first() else {
        return;
    };
    match mode % 3 {
        1 => {
            if rest.len() < 2 {
                return;
            }
            let length = usize::from(u16::from_be_bytes([rest[0], rest[1]]));
            let rest = &rest[2..];
            let length = length.min(rest.len());
            let (text, records) = rest.split_at(length);
            run(&split_records(records), &[text]);
        }
        2 => {
            if rest.len() < 2 {
                return;
            }
            let code_length = 1 + u32::from(rest[0]) % 24;
            let count = usize::from(rest[1]);
            let mut pos = 2;
            let mut phrases: Vec<(&[u8], bool)> = Vec::new();
            for _ in 0..count {
                let Some(&head) = rest.get(pos) else {
                    break;
                };
                pos += 1;
                let len = usize::from(head & 0x7F).min(rest.len() - pos);
                phrases.push((&rest[pos..pos + len], head & 0x80 != 0));
                pos += len;
            }
            let text = &rest[pos..];
            let huff = huff_record(code_length);
            let cdic = cdic_record(&phrases);
            run(&[&huff, &cdic], &[text]);
        }
        _ => {
            // Arbitrary records with a fixed text: the dictionary parser alone.
            run(&split_records(rest), &[rest]);
        }
    }
});
