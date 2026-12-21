use super::*;

#[test]
fn crc_matches_the_png_check_value() {
    assert_eq!(crc32(b"IEND"), 0xAE42_6082);
    assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
}

#[test]
fn encodes_a_readable_png() {
    let pixels: Vec<u8> = (0..2 * 3 * 3).map(|i| (i * 17) as u8).collect();
    let png = encode(2, 3, 3, &pixels);
    let decoded = image::load_from_memory(&png).unwrap().to_rgb8();
    assert_eq!(decoded.dimensions(), (2, 3));
    assert_eq!(decoded.into_raw(), pixels);
}

fn header(png: &[u8]) -> (u8, u8) {
    (png[24], png[25])
}

#[test]
fn writes_an_image_of_two_colors_with_a_one_bit_palette() {
    let (black, white) = ([0u8, 0, 0], [255u8, 250, 240]);
    let pixels: Vec<u8> = (0..11 * 5)
        .flat_map(|i| if i % 3 == 0 { black } else { white })
        .collect();
    let png = encode(11, 5, 3, &pixels);
    assert_eq!(header(&png), (1, 3));
    let decoded = image::load_from_memory(&png).unwrap().to_rgb8();
    assert_eq!(decoded.dimensions(), (11, 5));
    assert_eq!(decoded.into_raw(), pixels);
}

#[test]
fn keeps_the_alpha_of_a_palette_image() {
    let pixels: Vec<u8> = (0..9 * 4)
        .flat_map(|i| if i % 2 == 0 { [0u8, 255] } else { [0u8, 0] })
        .collect();
    let png = encode(9, 4, 2, &pixels);
    assert_eq!(header(&png), (1, 3));
    let decoded = image::load_from_memory(&png).unwrap().to_rgba8();
    let expected: Vec<u8> = pixels
        .chunks(2)
        .flat_map(|p| [p[0], p[0], p[0], p[1]])
        .collect();
    assert_eq!(decoded.into_raw(), expected);
}

#[test]
fn writes_packed_indices_with_their_palette() {
    // Two rows of three 2-bit indices: 0 1 2 and 0 2 1.
    let palette = [255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0];
    let png = encode_indexed(3, 2, 2, 3, &palette, &[0x18, 0x24]);
    assert_eq!(header(&png), (2, 3));
    let decoded = image::load_from_memory(&png).unwrap().to_rgb8();
    assert_eq!(
        decoded.into_raw(),
        [
            255, 0, 0, 0, 255, 0, 0, 0, 255, 255, 0, 0, 0, 0, 255, 0, 255, 0
        ]
    );
    // A gray palette.
    let png = encode_indexed(8, 1, 1, 1, &[0, 255], &[0b1010_0000]);
    let decoded = image::load_from_memory(&png).unwrap().to_luma8();
    assert_eq!(decoded.into_raw(), [255, 0, 255, 0, 0, 0, 0, 0]);
}

#[test]
fn writes_an_image_of_many_colors_as_true_color() {
    // 400 pixels, each of its own color.
    let pixels: Vec<u8> = (0..400u32)
        .flat_map(|i| [(i % 20 * 12) as u8, (i / 20 * 12) as u8, 7])
        .collect();
    let png = encode(20, 20, 3, &pixels);
    assert_eq!(header(&png), (8, 2));
    let decoded = image::load_from_memory(&png).unwrap().to_rgb8();
    assert_eq!(decoded.into_raw(), pixels);
}
