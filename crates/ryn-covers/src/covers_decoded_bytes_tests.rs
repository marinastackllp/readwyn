//! A cover under the pixel limit whose decode needs more bytes than the limit of the
//! decoder does not decode: a PNG of 16 bits for each channel takes 8 bytes for each
//! pixel.

use super::*;

/// Writes a PNG of `side` x `side` pixels of RGBA with `depth` bits for each channel.
fn write_png(path: &Path, side: u32, depth: png::BitDepth) {
    let file = fs::File::create(path).unwrap();
    let mut encoder = png::Encoder::new(BufWriter::new(file), side, side);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(depth);
    let mut writer = encoder.write_header().unwrap();
    let bytes_per_pixel = if depth == png::BitDepth::Sixteen {
        8
    } else {
        4
    };
    let data = vec![0x40u8; (side * side) as usize * bytes_per_pixel];
    writer.write_image_data(&data).unwrap();
    writer.finish().unwrap();
}

#[core::prelude::v1::test]
fn a_deep_png_over_the_decoded_bytes_does_not_decode() {
    let dir = tempfile::tempdir().unwrap();
    let deep = dir.path().join("deep.png");
    let plain = dir.path().join("plain.png");
    write_png(&deep, 64, png::BitDepth::Sixteen);
    write_png(&plain, 64, png::BitDepth::Eight);
    // 64 x 64 pixels: 16 KiB at 4 bytes for each pixel, 32 KiB at 8.
    let limit = 20 * 1024;
    assert!(decode_full_within(&plain, limit).is_some());
    assert!(decode_full_within(&deep, limit).is_none());
    assert!(decode_full_within(&deep, 64 * 1024).is_some());
    assert_eq!(ryn_formats::MAX_DECODED_IMAGE_BYTES, MAX_COVER_PIXELS * 4);
}
