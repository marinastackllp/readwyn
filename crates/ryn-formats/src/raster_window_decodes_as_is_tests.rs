use std::io::Write;

use super::*;

fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    out.extend_from_slice(&[0; 4]);
}

fn zlib(data: &[u8]) -> Vec<u8> {
    let mut encoder = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    encoder.write_all(data).unwrap();
    encoder.finish().unwrap()
}

fn png_with(extra: &[(&[u8; 4], Vec<u8>)], after: &[(&[u8; 4], Vec<u8>)]) -> Vec<u8> {
    let (width, height) = (60u32, 90u32);
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut header = Vec::new();
    header.extend_from_slice(&width.to_be_bytes());
    header.extend_from_slice(&height.to_be_bytes());
    header.extend_from_slice(&[8, 0, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &header);
    for (kind, data) in extra {
        chunk(&mut out, kind, data);
    }
    let rows = vec![0u8; (width as usize + 1) * height as usize];
    chunk(&mut out, b"IDAT", &zlib(&rows));
    for (kind, data) in after {
        chunk(&mut out, kind, data);
    }
    chunk(&mut out, b"IEND", &[]);
    out
}

fn text(value: &str) -> (&'static [u8; 4], Vec<u8>) {
    let mut data = b"Comment\0".to_vec();
    data.extend_from_slice(value.as_bytes());
    (b"tEXt", data)
}

#[test]
fn a_png_without_a_profile_and_with_a_few_text_chunks_shows_as_it_is() {
    assert!(window_decodes_as_is(&png_with(&[], &[])));
    let few = vec![text("zoo"); MAX_KEPT_PNG_CHUNKS];
    assert!(window_decodes_as_is(&png_with(&few, &[])));
    let exif = (b"eXIf", vec![0u8; 1000]);
    assert!(window_decodes_as_is(&png_with(&[exif], &[text("zoo")])));
}

#[test]
fn a_png_with_a_colour_profile_does_not_show_as_it_is() {
    let mut profile = b"zoo profile\0\0".to_vec();
    profile.extend(zlib(&vec![0u8; 1 << 20]));
    assert!(!window_decodes_as_is(&png_with(&[(b"iCCP", profile)], &[])));
    let mut small = b"zoo profile\0\0".to_vec();
    small.extend(zlib(&[0u8; 16]));
    assert!(!window_decodes_as_is(&png_with(&[(b"iCCP", small)], &[])));
}

#[test]
fn a_png_with_many_text_chunks_does_not_show_as_it_is() {
    let many = vec![text("zoo"); MAX_KEPT_PNG_CHUNKS + 1];
    assert!(!window_decodes_as_is(&png_with(&many, &[])));
    let before = vec![text("zoo"); MAX_KEPT_PNG_CHUNKS];
    assert!(!window_decodes_as_is(&png_with(&before, &[text("zoo")])));
    let mut compressed = b"Comment\0\0".to_vec();
    compressed.extend(zlib(b"zoo"));
    let many = vec![(b"zTXt", compressed); MAX_KEPT_PNG_CHUNKS + 1];
    assert!(!window_decodes_as_is(&png_with(&many, &[])));
}

#[test]
fn a_png_with_a_long_text_chunk_does_not_show_as_it_is() {
    let long = "z".repeat(MAX_KEPT_PNG_BYTES as usize);
    assert!(!window_decodes_as_is(&png_with(&[text(&long)], &[])));
    let exif = (b"eXIf", vec![0u8; MAX_KEPT_PNG_BYTES as usize + 1]);
    assert!(!window_decodes_as_is(&png_with(&[exif], &[])));
}

#[test]
fn a_png_with_a_cut_text_chunk_counts_the_length_that_the_chunk_gives() {
    let mut png = png_with(&[], &[]);
    png.truncate(33);
    png.extend_from_slice(&u32::MAX.to_be_bytes());
    png.extend_from_slice(b"tEXt");
    png.extend_from_slice(b"Comment\0zoo");
    assert!(!window_decodes_as_is(&png));
}

#[test]
fn a_still_image_of_another_format_shows_as_it_is_and_an_animation_does_not() {
    let picture = DynamicImage::ImageRgb8(RgbImage::from_pixel(40, 60, image::Rgb([9, 9, 9])));
    let mut jpeg = Vec::new();
    picture
        .write_to(&mut Cursor::new(&mut jpeg), ImageFormat::Jpeg)
        .unwrap();
    assert!(window_decodes_as_is(&jpeg));
    let mut gif = Vec::new();
    DynamicImage::ImageRgba8(picture.to_rgba8())
        .write_to(&mut Cursor::new(&mut gif), ImageFormat::Gif)
        .unwrap();
    assert!(window_decodes_as_is(&gif));
    let mut animated = Vec::new();
    {
        use image::codecs::gif::GifEncoder;
        use image::{Delay, Frame, Rgba};
        let mut encoder = GifEncoder::new(&mut animated);
        let frames = (0..3u8).map(|k| {
            let buffer = RgbaImage::from_pixel(40, 60, Rgba([k * 50, 0, 0, 255]));
            Frame::from_parts(buffer, 0, 0, Delay::from_numer_denom_ms(100, 1))
        });
        encoder.encode_frames(frames).unwrap();
    }
    assert!(!window_decodes_as_is(&animated));
    assert!(!window_decodes_as_is(b"<svg/>"));
}

fn holds(haystack: &[u8], needle: &[u8]) -> bool {
    haystack
        .windows(needle.len())
        .any(|window| window == needle)
}

#[test]
fn a_png_for_the_window_leaves_out_the_profile_and_the_text_chunks() {
    let mut profile = b"zoo profile\0\0".to_vec();
    profile.extend(zlib(&vec![0u8; 1 << 20]));
    let mut extra = vec![(b"iCCP", profile)];
    extra.extend(vec![text("zoo"); MAX_KEPT_PNG_CHUNKS + 1]);
    let png = png_with(&extra, &[text("after")]);
    let clean = png_for_window(&png).unwrap();
    assert!(window_decodes_as_is(&clean));
    for kind in [b"iCCP", b"tEXt"] {
        assert!(!holds(&clean, kind));
    }
    assert_eq!(clean, png_with(&[], &[]));
    assert_eq!(header(&clean), header(&png));
}

#[test]
fn a_png_that_shows_as_it_is_and_another_image_get_no_copy_for_the_window() {
    assert_eq!(png_for_window(&png_with(&[], &[text("zoo")])), None);
    assert_eq!(png_for_window(b"GIF89a"), None);
    assert_eq!(png_for_window(b"<svg/>"), None);
}

#[test]
fn a_png_for_the_window_ends_at_a_cut_profile() {
    let mut png = png_with(&[], &[]);
    png.truncate(33);
    png.extend_from_slice(&u32::MAX.to_be_bytes());
    png.extend_from_slice(b"iCCP");
    png.extend_from_slice(b"zoo profile\0\0");
    let clean = png_for_window(&png).unwrap();
    assert_eq!(clean, png[..33]);
}

#[test]
fn a_picture_over_the_largest_side_of_the_window_gets_a_smaller_copy() {
    let encoded = |width, height, format| {
        let mut bytes = Vec::new();
        DynamicImage::ImageRgb8(RgbImage::from_pixel(
            width,
            height,
            image::Rgb([9, 90, 200]),
        ))
        .write_to(&mut Cursor::new(&mut bytes), format)
        .unwrap();
        bytes
    };
    for (width, height, format, shown) in [
        (16, 65_535, ImageFormat::Png, (4, 16_384)),
        (20_000, 50, ImageFormat::Jpeg, (16_384, 41)),
        (20_000, 50, ImageFormat::Bmp, (16_384, 41)),
    ] {
        let copy = picture_for_window(encoded(width, height, format), MAX_COVER_PIXELS).unwrap();
        let copy = decode(&copy, MAX_DECODED_IMAGE_BYTES).unwrap().into_rgb8();
        assert_eq!(copy.dimensions(), shown, "{format:?}");
        let pixel = copy.get_pixel(2, 2).0;
        let near = pixel
            .iter()
            .zip([9, 90, 200])
            .all(|(&a, b)| a.abs_diff(b) < 4);
        assert!(near, "{format:?}: {pixel:?}");
    }
    let largest = encoded(16_384, 2, ImageFormat::Png);
    assert_eq!(
        picture_for_window(largest.clone(), MAX_COVER_PIXELS),
        Some(largest)
    );
    let refused = encoded(20_000, 50, ImageFormat::Png);
    assert_eq!(picture_for_window(refused, 20_000 * 49), None);
}
