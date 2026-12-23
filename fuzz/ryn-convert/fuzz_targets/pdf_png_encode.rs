#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_convert::fuzz_api::{pdf_png_encode, pdf_png_encode_indexed};

// The input keeps to what the decoder of `ryn_formats::pdf` gives. The pixel data can be shorter or
// longer than the size says.
fuzz_target!(|data: &[u8]| {
    if data.len() < 6 {
        return;
    }
    let width = 1 + u32::from(u16::from_le_bytes([data[0], data[1]]) % 256);
    let height = 1 + u32::from(u16::from_le_bytes([data[2], data[3]]) % 256);
    let rest = &data[6..];
    if data[4].is_multiple_of(2) {
        let channels = 1 + data[5] % 4;
        let _ = pdf_png_encode(width, height, channels, rest);
    } else {
        let bits = [1u8, 2, 4, 8][usize::from(data[5] % 4)];
        let channels: u8 = if data[5] & 4 == 0 { 1 } else { 3 };
        let colors = (1usize << bits) * usize::from(channels);
        let (palette, pixels) = rest.split_at(colors.min(rest.len()));
        let _ = pdf_png_encode_indexed(width, height, bits, channels, palette, pixels);
    }
});
