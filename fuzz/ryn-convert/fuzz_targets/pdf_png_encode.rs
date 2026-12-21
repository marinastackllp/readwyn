#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_convert::fuzz_api::{pdf_png_encode, pdf_png_encode_indexed};

// The PNG encoder of `pdf/png.rs` takes the decoded images of `ryn_formats::pdf`. The
// input keeps to what that decoder gives: a width and a height of at least 1, 1 to 4
// channels for pixels, and 1, 2, 4, or 8 bits with 1 or 3 palette channels for indexed
// images. The pixel data can be shorter or longer than the size says. The size stays
// small, so that a run does not spend its time on one large image.
//
// Bytes 0-1: width, 2-3: height, 4: the encoder, 5: channels and bits, then the
// palette (indexed images) and the pixel data.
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
