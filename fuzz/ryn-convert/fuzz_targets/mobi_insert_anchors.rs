#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_convert::fuzz_api::{mobi_filepos_targets, mobi_insert_anchors};

// The first 16 bytes also name four offsets, as the entries of an NCX index do, so that
// offsets inside tags, past the end, and inside UTF-8 sequences occur.
fuzz_target!(|data: &[u8]| {
    let mut targets = mobi_filepos_targets(data);
    for c in data.chunks_exact(4).take(4) {
        targets.insert(u32::from_be_bytes([c[0], c[1], c[2], c[3]]) as usize);
    }
    let out = mobi_insert_anchors(data, &targets);
    assert!(out.len() >= data.len());
});
