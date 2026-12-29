use super::*;

#[test]
fn sec_a_cover_over_the_decode_limit_decodes_at_a_reduced_size() {
    let mut png = std::io::Cursor::new(Vec::new());
    image::RgbaImage::from_pixel(1300, 26, image::Rgba([30, 90, 160, 255]))
        .write_to(&mut png, image::ImageFormat::Png)
        .unwrap();
    let cover = Cover {
        bytes: png.into_inner(),
        extension: "png".to_owned(),
        width: 1300,
        height: 26,
    };
    let in_full = 1300 * 26 * 4;
    let capped = cap_cover_within(cover, in_full - 1).unwrap();
    assert_eq!((capped.width, capped.height), (1200, 24));
}
