use super::*;

#[test]
fn a_palette_image_with_repeated_rows_keeps_its_pixels() {
    let (width, height) = (13u32, 9u32);
    let bands: Vec<u8> = (0..height)
        .flat_map(|y| {
            (0..width).flat_map(move |x| {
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
    let gray = vec![90u8; (width * height) as usize];
    let gray_in_rgb = vec![90u8; (width * height * 3) as usize];
    for (what, channels, pixels, expected) in [
        ("bands", 3, &bands, &bands),
        ("one gray", 1, &gray, &gray_in_rgb),
    ] {
        let png = encode(width, height, channels, pixels);
        let decoded = image::load_from_memory(&png).unwrap().to_rgb8();
        assert_eq!(decoded.dimensions(), (width, height), "{what}");
        assert_eq!(&decoded.into_raw(), expected, "{what}");
    }
}

#[test]
fn an_image_of_many_colors_keeps_its_palette() {
    let pixels: Vec<u8> = (0..400u32)
        .flat_map(|i| {
            let c = i % 200;
            [(c * 7 % 256) as u8, (c / 2) as u8, (c % 5 * 50) as u8]
        })
        .collect();
    let png = encode(20, 20, 3, &pixels);
    assert_eq!((png[24], png[25]), (8, 3));
    let decoded = image::load_from_memory(&png).unwrap().to_rgb8();
    assert_eq!(decoded.into_raw(), pixels);
}

#[test]
fn a_true_color_image_with_padded_rows_keeps_its_pixels() {
    let width = 300u32;
    let first: Vec<u8> = (0..width)
        .flat_map(|x| [(x % 256) as u8, (x / 2) as u8, 7])
        .collect();
    let mut pixels = first.clone();
    pixels.extend(std::iter::repeat_n(128u8, (width * 3 * 2) as usize));
    let png = encode(width, 5, 3, &pixels);
    assert_eq!((png[24], png[25]), (8, 2));
    let decoded = image::load_from_memory(&png).unwrap().to_rgb8();
    let mut expected = pixels.clone();
    expected.resize((width * 3 * 5) as usize, 0);
    assert_eq!(decoded.into_raw(), expected);
}
