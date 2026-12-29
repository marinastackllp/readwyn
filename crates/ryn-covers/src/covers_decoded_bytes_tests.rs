use super::*;

fn png(side: u32, depth: png::BitDepth) -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, side, side);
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
    out
}

#[core::prelude::v1::test]
fn a_deep_png_over_the_decoded_bytes_does_not_decode() {
    let deep = png(64, png::BitDepth::Sixteen);
    let plain = png(64, png::BitDepth::Eight);
    let limit = 20 * 1024;
    assert!(raster::decode(&plain, limit).is_some());
    assert!(raster::decode(&deep, limit).is_none());
    assert!(raster::decode(&deep, 64 * 1024).is_some());
    assert_eq!(ryn_formats::MAX_DECODED_IMAGE_BYTES, MAX_COVER_PIXELS * 4);
}
