//! The MOBI writer decodes no image that takes more than
//! `ryn_formats::MAX_DECODED_IMAGE_BYTES` when it decodes (`docs/security.md`).

use super::*;

/// The CRC-32 of a PNG chunk.
fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

/// A PNG of `width` x `height` pixels of RGBA with 16 bits for each channel. Its data is
/// an empty zlib stream: only its header reads.
fn png_header(width: u32, height: u32) -> Vec<u8> {
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut chunk = |kind: &[u8], data: &[u8]| {
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        let mut body = kind.to_vec();
        body.extend_from_slice(data);
        out.extend_from_slice(&body);
        out.extend_from_slice(&crc32(&body).to_be_bytes());
    };
    let mut header = Vec::new();
    header.extend_from_slice(&width.to_be_bytes());
    header.extend_from_slice(&height.to_be_bytes());
    header.extend_from_slice(&[16, 6, 0, 0, 0]);
    chunk(b"IHDR", &header);
    chunk(b"IDAT", &[0x78, 0x9C, 0x03, 0x00, 0x00, 0x00, 0x00, 0x01]);
    chunk(b"IEND", &[]);
    out
}

#[test]
fn an_image_that_takes_too_much_memory_when_it_decodes_is_left_out() {
    assert_eq!(
        prepare_image("images/large.png", &png_header(8000, 8000)),
        None
    );
    // The control: a small PNG stays as it is.
    let small = png_header(100, 100);
    assert_eq!(prepare_image("images/small.png", &small), Some(small));
}

#[test]
fn an_image_of_another_format_than_its_name_is_left_out() {
    // A BMP named `.png`: it decodes only as the format that its name gives.
    let mut bmp = Vec::new();
    image::RgbImage::new(20, 30)
        .write_to(&mut std::io::Cursor::new(&mut bmp), image::ImageFormat::Bmp)
        .unwrap();
    assert_eq!(prepare_image("OEBPS/images/chart.png", &bmp), None);
    // The control: under its own name, it becomes a JPEG.
    let jpeg = prepare_image("OEBPS/images/chart.bmp", &bmp).unwrap();
    assert_eq!(ryn_formats::image_extension(&jpeg), Some("jpg"));
}
