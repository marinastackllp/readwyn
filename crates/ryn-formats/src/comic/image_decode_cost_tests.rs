use super::*;

fn gif(screen: (u16, u16), frames: &[(u16, u16, u16, u16)]) -> Vec<u8> {
    let mut b = b"GIF89a".to_vec();
    b.extend(screen.0.to_le_bytes());
    b.extend(screen.1.to_le_bytes());
    b.extend([0x00, 0x00, 0x00]);
    b.extend([0x21, 0xF9, 0x04, 0x00, 0x0A, 0x00, 0x00, 0x00]);
    for &(left, top, width, height) in frames {
        b.push(0x2C);
        for value in [left, top, width, height] {
            b.extend(value.to_le_bytes());
        }
        b.push(0x00);
        b.extend([0x02, 0x02, 0x4C, 0x01, 0x00]);
    }
    b.push(0x3B);
    b
}

fn png(width: u32, height: u32, depth: u8, colour: u8) -> Vec<u8> {
    let mut b = b"\x89PNG\r\n\x1a\n".to_vec();
    b.extend(13u32.to_be_bytes());
    b.extend(b"IHDR");
    b.extend(width.to_be_bytes());
    b.extend(height.to_be_bytes());
    b.extend([depth, colour, 0, 0, 0]);
    b.extend([0; 4]);
    b
}

#[test]
fn a_gif_frame_outside_its_logical_screen_is_damaged() {
    let bytes = gif((100, 150), &[(0, 0, 8000, 8000)]);
    assert_eq!(image_size(&bytes), Some((100, 150)));
    assert_eq!(decode_cost(&bytes), Some(DecodeCost::FrameOutsideScreen));
    let bytes = gif((100, 150), &[(50, 0, 60, 150)]);
    assert_eq!(decode_cost(&bytes), Some(DecodeCost::FrameOutsideScreen));
}

#[test]
fn each_frame_of_an_animation_counts() {
    let frames = [(0, 0, 400, 600), (10, 10, 100, 100), (0, 0, 400, 600)];
    let bytes = gif((400, 600), &frames);
    assert_eq!(
        decode_cost(&bytes),
        Some(DecodeCost::Bytes(3 * 400 * 600 * 4))
    );
    let cut = &bytes[..bytes.len() - 8];
    assert_eq!(decode_cost(cut), Some(DecodeCost::Bytes(2 * 400 * 600 * 4)));

    let mut webp = b"RIFF\0\0\0\0WEBPVP8X\x0A\0\0\0\x02\0\0\0".to_vec();
    webp.extend([0x8F, 0x01, 0x00, 0x57, 0x02, 0x00]);
    for (chunk, len) in [(b"ANIM", 6), (b"ANMF", 5), (b"ANMF", 16), (b"ANMF", 7)] {
        webp.extend(chunk);
        webp.extend((len as u32).to_le_bytes());
        webp.resize(webp.len() + len + len % 2, 0);
    }
    assert_eq!(
        decode_cost(&webp),
        Some(DecodeCost::Bytes(3 * 400 * 600 * 4))
    );
    assert!(is_animated(&webp));
}

#[test]
fn a_png_of_sixteen_bits_counts_its_decoded_bytes() {
    assert_eq!(
        decode_cost(&png(8000, 8000, 16, 6)),
        Some(DecodeCost::Bytes(8000 * 8000 * 8))
    );
    assert_eq!(
        decode_cost(&png(100, 100, 8, 2)),
        Some(DecodeCost::Bytes(100 * 100 * 4))
    );
    assert_eq!(
        decode_cost(&png(100, 100, 16, 2)),
        Some(DecodeCost::Bytes(100 * 100 * 6))
    );
}

#[test]
fn other_images_count_four_bytes_for_each_pixel() {
    let jpeg = tests::jpeg_header(30, 20, 0xC0, 0);
    assert_eq!(decode_cost(&jpeg), Some(DecodeCost::Bytes(30 * 20 * 4)));
    assert_eq!(decode_cost(b"not an image"), None);
}
