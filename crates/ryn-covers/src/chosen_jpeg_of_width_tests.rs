use super::*;

fn halves(width: u32, height: u32) -> image::DynamicImage {
    image::RgbImage::from_fn(width, height, |_, y| {
        image::Rgb(if y < height / 2 {
            [210, 30, 30]
        } else {
            [30, 30, 210]
        })
    })
    .into()
}

#[test]
fn a_cover_becomes_a_jpeg_with_the_width_and_the_same_picture() {
    for bytes in [
        png_of(&halves(90, 135)).unwrap(),
        jpeg_of(&halves(90, 135)).unwrap(),
    ] {
        let cover = jpeg_of_width(&bytes, 48).unwrap().unwrap();
        assert_eq!((cover.width, cover.height), (48, 72));
        assert_eq!(cover.extension, "jpg");
        let drawn = image::load_from_memory_with_format(&cover.bytes, image::ImageFormat::Jpeg)
            .unwrap()
            .to_rgb8();
        assert_eq!(drawn.dimensions(), (48, 72));
        assert!(drawn.get_pixel(24, 10).0[0] > 180);
        assert!(drawn.get_pixel(24, 60).0[2] > 180);
        let again = jpeg_of_width(&bytes, 48).unwrap().unwrap();
        assert_eq!(again.bytes, cover.bytes);
    }
}

#[test]
fn a_cover_that_is_too_narrow_is_not_enlarged() {
    let bytes = png_of(&halves(48, 72)).unwrap();
    assert_eq!(jpeg_of_width(&bytes, 49).unwrap(), None);
    let same = jpeg_of_width(&bytes, 48).unwrap().unwrap();
    assert_eq!((same.width, same.height), (48, 72));
    assert!(jpeg_of_width(b"no picture", 48).is_err());
}
