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

/// An Exif block whose one entry says that a quarter turn clockwise shows the image upright.
const QUARTER_TURN: &[u8] = b"MM\0\x2a\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01\0\x06\0\0\0\0\0\0";

/// A photo of a phone held upright: stored on its side, red on the left and blue on the
/// right, so it shows red at the top and blue at the bottom.
fn photo_on_its_side(
    width: u32,
    height: u32,
    encoder: impl FnOnce(&mut Vec<u8>, &image::RgbImage),
) -> Vec<u8> {
    let picture = image::RgbImage::from_fn(width, height, |x, _| {
        if x < width / 2 {
            image::Rgb([220, 20, 20])
        } else {
            image::Rgb([20, 20, 220])
        }
    });
    let mut bytes = Vec::new();
    encoder(&mut bytes, &picture);
    bytes
}

fn turned_jpeg(width: u32, height: u32) -> Vec<u8> {
    photo_on_its_side(width, height, |out, picture| {
        let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(out, 90);
        image::ImageEncoder::set_exif_metadata(&mut encoder, QUARTER_TURN.to_vec()).unwrap();
        encoder.encode_image(picture).unwrap();
    })
}

/// Checks that the cover shows red at the top and blue at the bottom without its Exif data,
/// as the window draws it.
fn assert_upright(cover: &CoverImage) {
    let shown = image::load_from_memory(&cover.bytes).unwrap().to_rgb8();
    assert_eq!(shown.dimensions(), (cover.width, cover.height));
    let (middle, height) = (cover.width / 2, cover.height);
    let top = shown.get_pixel(middle, height / 8);
    let bottom = shown.get_pixel(middle, height - height / 8);
    assert!(top[0] > 150 && top[2] < 100, "the top is {top:?}");
    assert!(
        bottom[2] > 150 && bottom[0] < 100,
        "the bottom is {bottom:?}"
    );
}

#[test]
fn a_chosen_photo_with_an_exif_turn_becomes_an_upright_cover() {
    let cover = checked_image(&turned_jpeg(60, 40)).unwrap();
    assert_eq!((cover.width, cover.height), (40, 60));
    assert_eq!(cover.extension, "jpg");
    assert_upright(&cover);
    // The save checks the cover again: it must not turn a second time.
    let again = checked_image(&cover.bytes).unwrap();
    assert_eq!(again.bytes, cover.bytes);
}

#[test]
fn a_chosen_photo_over_the_pixel_limit_is_upright_after_it_is_scaled_down() {
    let cover = checked_within(&turned_jpeg(600, 400), 60_000).unwrap();
    assert_eq!((cover.width, cover.height), (200, 300));
    assert_eq!(cover.extension, "jpg");
    assert_upright(&cover);
}

#[test]
fn a_chosen_png_or_webp_with_an_exif_turn_becomes_an_upright_png() {
    let png = photo_on_its_side(60, 40, |out, picture| {
        let mut encoder = image::codecs::png::PngEncoder::new(out);
        image::ImageEncoder::set_exif_metadata(&mut encoder, QUARTER_TURN.to_vec()).unwrap();
        picture.write_with_encoder(encoder).unwrap();
    });
    let webp = photo_on_its_side(60, 40, |out, picture| {
        let mut encoder = image::codecs::webp::WebPEncoder::new_lossless(out);
        image::ImageEncoder::set_exif_metadata(&mut encoder, QUARTER_TURN.to_vec()).unwrap();
        picture.write_with_encoder(encoder).unwrap();
    });
    for photo in [png, webp] {
        let cover = checked_image(&photo).unwrap();
        assert_eq!((cover.width, cover.height), (40, 60));
        assert_eq!(cover.extension, "png");
        assert_upright(&cover);
    }
}
