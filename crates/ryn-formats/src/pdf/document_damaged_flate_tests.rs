use std::io::Write as _;

use flate2::Compression;
use flate2::write::{DeflateEncoder, ZlibEncoder};

use super::*;

fn varied(len: u32) -> Vec<u8> {
    (0..len)
        .map(|i| (i.wrapping_mul(i) / 7 + i) as u8)
        .collect()
}

#[test]
fn a_flate_stream_with_a_wrong_checksum_keeps_all_its_bytes() {
    for len in [1, 20, 10_000, 200_000] {
        let plain = varied(len);
        let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(&plain).unwrap();
        let mut data = encoder.finish().unwrap();
        *data.last_mut().unwrap() ^= 1;
        let out = inflate(&data, MAX_STREAM_SIZE).unwrap();
        assert!(out == plain, "{} of {len} bytes", out.len());
    }
}

#[test]
fn a_damaged_flate_stream_keeps_the_bytes_before_the_damage() {
    const INVALID_BLOCK: [u8; 4] = [0xFF; 4];
    let plain = varied(10_000);
    let mut zlib = ZlibEncoder::new(Vec::new(), Compression::default());
    zlib.write_all(&plain).unwrap();
    zlib.flush().unwrap();
    let mut raw = DeflateEncoder::new(Vec::new(), Compression::default());
    raw.write_all(&plain).unwrap();
    raw.flush().unwrap();
    for start in [zlib.get_ref(), raw.get_ref()] {
        let data = [start.as_slice(), &INVALID_BLOCK].concat();
        let out = inflate(&data, MAX_STREAM_SIZE).unwrap();
        assert!(out == plain, "{} of {} bytes", out.len(), plain.len());
    }
}
