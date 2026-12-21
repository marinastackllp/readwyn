use super::*;

#[test]
fn a_tiff_webp_or_bmp_cover_becomes_a_png() {
    let picture = image::RgbImage::from_pixel(2, 3, image::Rgb([200, 30, 30]));
    for format in [
        image::ImageFormat::Tiff,
        image::ImageFormat::WebP,
        image::ImageFormat::Bmp,
    ] {
        let mut bytes = std::io::Cursor::new(Vec::new());
        picture.write_to(&mut bytes, format).unwrap();
        let cover = checked_image(bytes.get_ref()).unwrap();
        assert_eq!(cover.extension, "png", "{format:?}");
        assert_eq!((cover.width, cover.height), (2, 3));
        assert_eq!(
            image::guess_format(&cover.bytes).unwrap(),
            image::ImageFormat::Png
        );
    }
    assert!(checked_image(b"not an image").is_err());
}
