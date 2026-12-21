use super::*;

#[test]
fn a_blur_keeps_the_total_and_spreads_a_point() {
    let mut values = vec![0.0; 21 * 21];
    values[10 * 21 + 10] = 100.0;
    let out = blur(&values, 21, 21, 2.0);
    let total: f64 = out.iter().sum();
    assert!((total - 100.0).abs() < 0.01, "{total}");
    assert!(out[10 * 21 + 10] < 10.0 && out[10 * 21 + 12] > 0.5);
}

#[test]
fn the_shadow_falls_below_an_opaque_body() {
    let mut image = RgbaImage::new(64, 64);
    for y in 16..48 {
        for x in 16..48 {
            image.put_pixel(x, y, Rgba([255, 255, 255, 255]));
        }
    }
    let shadowed = with_shadow(&image);
    assert_eq!(shadowed.get_pixel(30, 30), &Rgba([255, 255, 255, 255]));
    assert_eq!(shadowed.get_pixel(30, 5)[3], 0);
    let below = shadowed.get_pixel(30, 48);
    assert!(below[3] > 0 && below[0] == 0, "{below:?}");
}

#[test]
fn a_padded_image_sits_in_the_middle() {
    let mut image = RgbaImage::new(2, 2);
    for p in image.pixels_mut() {
        *p = Rgba([255, 0, 0, 255]);
    }
    let out = padded(&image, 6, 4);
    assert_eq!((out.width(), out.height()), (6, 4));
    assert_eq!(out.get_pixel(2, 1).0, [255, 0, 0, 255]);
    assert_eq!(out.get_pixel(3, 2).0, [255, 0, 0, 255]);
    assert_eq!(out.get_pixel(1, 1).0[3], 0);
    assert_eq!(out.get_pixel(4, 2).0[3], 0);
}
