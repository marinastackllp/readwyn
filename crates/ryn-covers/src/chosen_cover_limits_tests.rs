use super::*;

const PACKAGE: &[u8] = b"PK\x03\x04 META-INF/container.xml";

fn holds(haystack: &[u8], needle: &[u8]) -> bool {
    haystack
        .windows(needle.len())
        .any(|window| window == needle)
}

fn encoded(image: &image::DynamicImage, format: image::ImageFormat) -> Vec<u8> {
    let mut out = Vec::new();
    image
        .write_to(&mut std::io::Cursor::new(&mut out), format)
        .unwrap();
    out
}

#[test]
fn a_png_over_the_pixel_limit_is_scaled_down_while_it_decodes() {
    let (width, height) = (5000u32, 4000u32);
    let mut png = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut png, width, height);
        encoder.set_color(png::ColorType::Grayscale);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().unwrap();
        writer
            .write_image_data(&vec![0x80u8; (width * height) as usize])
            .unwrap();
    }
    let cover = checked_image(&png).unwrap();
    assert_eq!(cover.extension, "png");
    assert!(u64::from(cover.width) * u64::from(cover.height) <= crate::MAX_CHOSEN_COVER_PIXELS);
    assert_eq!((cover.width, cover.height), (2500, 2000));
    let header = ryn_formats::raster::header(&cover.bytes).unwrap();
    assert_eq!((header.width, header.height), (2500, 2000));
}

#[test]
fn a_gif_frame_outside_its_screen_becomes_a_png_of_the_screen() {
    let frame = image::DynamicImage::ImageRgba8(image::RgbaImage::from_pixel(
        300,
        300,
        image::Rgba([200, 100, 50, 255]),
    ));
    let mut gif = encoded(&frame, image::ImageFormat::Gif);
    gif[6..10].copy_from_slice(&[1, 0, 1, 0]);
    let cover = checked_image(&gif).unwrap();
    assert_eq!(cover.extension, "png");
    assert_eq!((cover.width, cover.height), (1, 1));
}

#[test]
fn the_bytes_after_a_chosen_image_do_not_reach_the_cover() {
    let picture = image::DynamicImage::ImageRgb8(image::RgbImage::from_pixel(
        2,
        3,
        image::Rgb([20, 120, 220]),
    ));
    let gif = encoded(&picture, image::ImageFormat::Gif);
    let mut two_faces = gif.clone();
    two_faces.extend_from_slice(PACKAGE);
    let cover = checked_image(&two_faces).unwrap();
    assert_eq!(cover.extension, "png");
    assert!(!holds(&cover.bytes, b"META-INF/container.xml"));

    let jpeg = ryn_fixtures::books::cover_jpeg([10, 200, 10], [5, 100, 5]);
    let mut two_faces = jpeg.clone();
    two_faces.extend_from_slice(PACKAGE);
    let cover = checked_image(&two_faces).unwrap();
    assert_eq!(cover.extension, "jpg");
    assert_eq!(cover.bytes, jpeg);
}

#[test]
fn a_chosen_png_cut_in_its_image_data_is_refused() {
    let mut seed = 7u32;
    let noise = image::DynamicImage::ImageRgb8(image::RgbImage::from_fn(60, 90, |_, _| {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        let [a, b, c, _] = seed.to_be_bytes();
        image::Rgb([a, b, c])
    }));
    let png = encoded(&noise, image::ImageFormat::Png);
    assert!(checked_image(&png).is_ok());
    assert!(checked_image(&png[..png.len() - 1000]).is_err());
}

#[test]
fn a_picture_over_the_byte_limit_gets_smaller_and_keeps_its_format() {
    let noise = image::RgbImage::from_fn(300, 200, |x, y| {
        let value = x.wrapping_mul(0x9e37_79b1) ^ y.wrapping_mul(0x85eb_ca6b);
        image::Rgb([value as u8, (value >> 11) as u8, (value >> 23) as u8])
    });
    let noise = image::DynamicImage::ImageRgb8(noise);
    for (format, extension) in [
        (image::ImageFormat::Png, "png"),
        (image::ImageFormat::Jpeg, "jpg"),
    ] {
        let picture = encoded(&noise, format);
        assert_eq!(picture_within(&picture, picture.len()).unwrap(), None);
        let max = picture.len() / 3;
        let small = picture_within(&picture, max).unwrap().unwrap();
        assert!(small.bytes.len() <= max, "{}", small.bytes.len());
        assert_eq!(small.extension, extension);
        assert!((60..300).contains(&small.width), "{}", small.width);
        assert_eq!(checked_image(&small.bytes).unwrap(), small);
    }
}
