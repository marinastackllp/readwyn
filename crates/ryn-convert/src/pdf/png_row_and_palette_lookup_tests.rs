use super::*;

#[test]
fn a_palette_image_with_repeated_rows_keeps_its_pixels() {
    let (width, height) = (13u32, 9u32);
    let pixels: Vec<u8> = (0..height)
        .flat_map(|y| {
            (0..width).flat_map(move |x| {
                // Rows 0-3 alike, rows 4-6 alike, rows 7-8 alike.
                let band = if y < 4 {
                    0
                } else if y < 7 {
                    1
                } else {
                    2
                };
                let v = ((x + band) % 3 * 100) as u8;
                [v, v / 2, 255 - v]
            })
        })
        .collect();
    let png = encode(width, height, 3, &pixels);
    let decoded = image::load_from_memory(&png).unwrap().to_rgb8();
    assert_eq!(decoded.dimensions(), (width, height));
    assert_eq!(decoded.into_raw(), pixels);
}

/// A plain image (as the padding of an empty stream makes it) encodes and decodes.
#[test]
fn a_plain_image_keeps_its_pixels() {
    let pixels = vec![0u8; 300 * 200];
    let png = encode(300, 200, 1, &pixels);
    let decoded = image::load_from_memory(&png).unwrap().to_luma8();
    assert_eq!(decoded.dimensions(), (300, 200));
    assert_eq!(decoded.into_raw(), pixels);
}

/// An image of 200 colors: past the first colors the index comes from the lookup.
#[test]
fn an_image_of_many_colors_keeps_its_palette() {
    let pixels: Vec<u8> = (0..400u32)
        .flat_map(|i| {
            let c = i % 200;
            [(c * 7 % 256) as u8, (c / 2) as u8, (c % 5 * 50) as u8]
        })
        .collect();
    let png = encode(20, 20, 3, &pixels);
    // 200 colors take 8 bits a pixel.
    assert_eq!((png[24], png[25]), (8, 3));
    let decoded = image::load_from_memory(&png).unwrap().to_rgb8();
    assert_eq!(decoded.into_raw(), pixels);
}

/// A true-color image with pixels for its first row only: the padded rows repeat, and
/// both choices of filter for a repeated row decode to the right pixels.
#[test]
fn a_true_color_image_with_padded_rows_keeps_its_pixels() {
    let width = 300u32;
    // The first row: 300 colors, so no palette.
    let first: Vec<u8> = (0..width)
        .flat_map(|x| [(x % 256) as u8, (x / 2) as u8, 7])
        .collect();
    // Rows 1-2 are mid gray (the Up filter wins), rows 3-4 are missing (zeros: no
    // filter wins).
    let mut pixels = first.clone();
    pixels.extend(std::iter::repeat_n(128u8, (width * 3 * 2) as usize));
    let png = encode(width, 5, 3, &pixels);
    assert_eq!((png[24], png[25]), (8, 2));
    let decoded = image::load_from_memory(&png).unwrap().to_rgb8();
    let mut expected = pixels.clone();
    expected.resize((width * 3 * 5) as usize, 0);
    assert_eq!(decoded.into_raw(), expected);
}
