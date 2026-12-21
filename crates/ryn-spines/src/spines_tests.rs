use super::*;
use image::ImageFormat;

#[test]
fn a_kept_ground_keeps_its_ink_and_its_panel() {
    let rgba = vec![90u8; (SPINE_IMAGE_WIDTH * SPINE_IMAGE_HEIGHT * 4) as usize];
    let png = ground_png(&rgba, Rgb(240, 236, 226), Some(Rgb(10, 20, 30))).unwrap();
    assert_eq!(
        ground_colors(&png),
        Some((Rgb(240, 236, 226), Some(Rgb(10, 20, 30))))
    );
    let png = ground_png(&rgba, Rgb(1, 2, 3), None).unwrap();
    assert_eq!(ground_colors(&png), Some((Rgb(1, 2, 3), None)));
    let decoded = image::load_from_memory_with_format(&png, ImageFormat::Png).unwrap();
    assert_eq!(
        (decoded.width(), decoded.height()),
        (SPINE_IMAGE_WIDTH, SPINE_IMAGE_HEIGHT)
    );
    assert_eq!(ground_colors(b"not a png"), None);
}

#[test]
fn a_transparent_part_of_a_printed_spine_is_white() {
    let image = DynamicImage::ImageRgba8(image::RgbaImage::from_pixel(
        2,
        2,
        image::Rgba([0, 0, 0, 0]),
    ));
    assert_eq!(on_white(image).get_pixel(0, 0).0, [255, 255, 255]);
}
