use std::io::Write;

use super::*;

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8], good_crc: bool) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let mut body = kind.to_vec();
    body.extend_from_slice(data);
    out.extend_from_slice(&body);
    let crc = if good_crc { crc32(&body) } else { 0 };
    out.extend_from_slice(&crc.to_be_bytes());
}

fn zlib(data: &[u8]) -> Vec<u8> {
    let mut encoder = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    encoder.write_all(data).unwrap();
    encoder.finish().unwrap()
}

fn grey_png(width: u32, height: u32, grey: u8, extra: &[(&[u8; 4], Vec<u8>)]) -> Vec<u8> {
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut header = Vec::new();
    header.extend_from_slice(&width.to_be_bytes());
    header.extend_from_slice(&height.to_be_bytes());
    header.extend_from_slice(&[8, 0, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &header, true);
    for (kind, data) in extra {
        chunk(&mut out, kind, data, true);
    }
    let mut rows = Vec::new();
    for _ in 0..height {
        rows.push(0);
        rows.extend(std::iter::repeat_n(grey, width as usize));
    }
    chunk(&mut out, b"IDAT", &zlib(&rows), true);
    chunk(&mut out, b"IEND", &[], true);
    out
}

fn encoded(image: &DynamicImage, format: ImageFormat) -> Vec<u8> {
    let mut out = Vec::new();
    image.write_to(&mut Cursor::new(&mut out), format).unwrap();
    out
}

fn noise(width: u32, height: u32) -> DynamicImage {
    let mut seed = 7u32;
    DynamicImage::ImageRgb8(RgbImage::from_fn(width, height, |_, _| {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        let [a, b, c, _] = seed.to_be_bytes();
        image::Rgb([a, b, c])
    }))
}

#[test]
fn the_decoded_bytes_of_a_png_come_from_its_header_alone() {
    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut header = Vec::new();
    header.extend_from_slice(&600u32.to_be_bytes());
    header.extend_from_slice(&900u32.to_be_bytes());
    header.extend_from_slice(&[8, 0, 0, 0, 0]);
    chunk(&mut png, b"IHDR", &header, true);
    let mut profile = b"zoo profile\0\0".to_vec();
    profile.extend(zlib(&vec![0u8; 1 << 20]));
    chunk(&mut png, b"iCCP", &profile, false);
    assert_eq!(decoded_bytes(&png), Some(600 * 900));
    assert_eq!(crate::decoded_image_bytes(&png), Some(600 * 900));
    let header = header_of(&png);
    assert_eq!((header.width, header.height), (600, 900));
}

fn header_of(bytes: &[u8]) -> Header {
    header(bytes).unwrap()
}

#[test]
fn a_png_decodes_without_its_colour_profile_and_its_text_chunks() {
    let mut profile = b"zoo profile\0\0".to_vec();
    profile.extend(zlib(&vec![0u8; 16 << 20]));
    let mut extra = vec![(b"iCCP", profile)];
    for _ in 0..1000 {
        extra.push((b"tEXt", b"Comment\0zoo".to_vec()));
    }
    let png = grey_png(60, 90, 0x80, &extra);
    let image = decode(&png, 1 << 20).unwrap();
    assert_eq!((image.width(), image.height()), (60, 90));
    assert!(decodes(&png));
    assert!(crate::meta::checked_cover(png).is_some());
}

#[test]
fn a_png_cut_in_its_image_data_does_not_decode() {
    let png = encoded(&noise(60, 90), ImageFormat::Png);
    assert!(decodes(&png));
    let cut = &png[..png.len() - 1000];
    assert!(header(cut).is_some());
    assert!(!decodes(cut));
    assert!(crate::meta::checked_cover(cut.to_vec()).is_none());
}

#[test]
fn a_png_signature_before_a_jpeg_is_no_image() {
    let mut bytes = b"\x89PNG\r\n\x1a\n".to_vec();
    bytes.extend(encoded(&noise(60, 90), ImageFormat::Jpeg));
    assert_eq!(header(&bytes), None);
    assert!(!decodes(&bytes));
    assert_eq!(crate::checked_image_extension(&bytes), None);
    assert!(crate::meta::checked_cover(bytes).is_none());
}

fn gif_with_frame(screen: u16, frame: u16) -> Vec<u8> {
    let mut out = Vec::new();
    {
        let palette = [0, 0, 0, 200, 100, 50];
        let mut encoder = gif::Encoder::new(&mut out, screen, screen, &palette).unwrap();
        let pixels = vec![1u8; usize::from(frame) * usize::from(frame)];
        let frame = gif::Frame {
            width: frame,
            height: frame,
            buffer: std::borrow::Cow::Owned(pixels),
            ..gif::Frame::default()
        };
        encoder.write_frame(&frame).unwrap();
    }
    out
}

#[test]
fn a_gif_frame_outside_its_screen_decodes_clipped_to_the_screen() {
    let gif = gif_with_frame(1, 300);
    assert_eq!(decoded_bytes(&gif), Some(u64::MAX));
    let picture = decode_within(&gif, 16 << 20, MAX_DECODED_IMAGE_BYTES)
        .unwrap()
        .into_rgba8();
    assert_eq!(picture.dimensions(), (1, 1));
    assert_eq!(picture.get_pixel(0, 0).0, [200, 100, 50, 255]);
    assert!(first_frame_decodes(&gif));
    let gif = gif_with_frame(40, 40);
    assert_eq!(decoded_bytes(&gif), Some(40 * 40 * 4));
    let picture = decode(&gif, MAX_DECODED_IMAGE_BYTES).unwrap();
    assert_eq!((picture.width(), picture.height()), (40, 40));
}

#[test]
fn the_rows_of_an_interlaced_gif_fill_the_frame_in_four_passes() {
    let rows: Vec<u32> = (0..10).map(|index| interlaced_row(index, 10)).collect();
    assert_eq!(rows, [0, 8, 4, 2, 6, 1, 3, 5, 7, 9]);
    assert_eq!(interlaced_row(0, 1), 0);

    let greys: Vec<u8> = (0..10u8).flat_map(|row| [row * 20; 3]).collect();
    let mut gif = Vec::new();
    let mut encoder = gif::Encoder::new(&mut gif, 1, 10, &greys).unwrap();
    encoder
        .write_frame(&gif::Frame {
            width: 1,
            height: 10,
            interlaced: true,
            buffer: std::borrow::Cow::Borrowed(&[0, 8, 4, 2, 6, 1, 3, 5, 7, 9]),
            ..gif::Frame::default()
        })
        .unwrap();
    drop(encoder);
    let picture = decode(&gif, MAX_DECODED_IMAGE_BYTES).unwrap().into_luma8();
    let rows: Vec<u8> = picture.pixels().map(|pixel| pixel.0[0]).collect();
    assert_eq!(rows, [0, 20, 40, 60, 80, 100, 120, 140, 160, 180]);
}

fn cmyk_jpeg(side: u16) -> Vec<u8> {
    let mut b = vec![0xFF, 0xD8];
    b.extend_from_slice(&[0xFF, 0xEE, 0x00, 0x0E]);
    b.extend_from_slice(b"Adobe");
    b.extend_from_slice(&[0x00, 0x64, 0, 0, 0, 0, 0]);
    b.extend_from_slice(&[0xFF, 0xDB, 0x00, 0x43, 0x00]);
    b.extend_from_slice(&[1u8; 64]);
    b.extend_from_slice(&[0xFF, 0xC0, 0x00, 0x14, 0x08]);
    b.extend_from_slice(&side.to_be_bytes());
    b.extend_from_slice(&side.to_be_bytes());
    b.extend_from_slice(&[0x04, 1, 0x11, 0, 2, 0x11, 0, 3, 0x11, 0, 4, 0x11, 0]);
    for class in [0x00, 0x10] {
        b.extend_from_slice(&[0xFF, 0xC4, 0x00, 0x14, class, 0x01]);
        b.extend_from_slice(&[0u8; 15]);
        b.push(0x00);
    }
    b.extend_from_slice(&[
        0xFF, 0xDA, 0x00, 0x0E, 0x04, 1, 0x00, 2, 0x00, 3, 0x00, 4, 0x00, 0x00, 0x3F, 0x00,
    ]);
    let blocks = usize::from(side).div_ceil(8).pow(2) * 4;
    b.extend(std::iter::repeat_n(0u8, blocks.div_ceil(4) + 16));
    b.extend_from_slice(&[0xFF, 0xD9]);
    b
}

#[test]
fn a_cmyk_jpeg_decodes_at_a_scale() {
    let jpeg = cmyk_jpeg(512);
    let image = decode_scaled(&jpeg, 64, 64).unwrap();
    assert_eq!((image.width(), image.height()), (64, 64));
    // Half of each ink: (1 - C) x (1 - K) is a quarter of the light.
    let pixel = image.as_rgb8().unwrap().get_pixel(32, 32).0;
    assert!(pixel.iter().all(|v| v.abs_diff(64) <= 2), "{pixel:?}");
    assert!(decodes(&jpeg));
}

fn progressive_jpeg(scans: usize) -> Vec<u8> {
    let mut b = vec![0xFF, 0xD8, 0xFF, 0xDB, 0x00, 0x43, 0x00];
    b.extend_from_slice(&[1u8; 64]);
    b.extend_from_slice(&[0xFF, 0xC2, 0x00, 0x0B, 0x08]);
    b.extend_from_slice(&[0x00, 0x10, 0x00, 0x10, 0x01, 1, 0x11, 0]);
    for (class, symbol) in [(0x00, 0x00), (0x10, 0xE0)] {
        b.extend_from_slice(&[0xFF, 0xC4, 0x00, 0x14, class, 0x01]);
        b.extend_from_slice(&[0u8; 15]);
        b.push(symbol);
    }
    b.extend_from_slice(&[0xFF, 0xDA, 0x00, 0x08, 0x01, 1, 0x00, 0, 0, 0]);
    b.extend_from_slice(&[0u8; 8]);
    for _ in 0..scans {
        b.extend_from_slice(&[0xFF, 0xDA, 0x00, 0x08, 0x01, 1, 0x00, 1, 0x3F, 0]);
        b.extend_from_slice(&[0u8; 4]);
    }
    b.extend_from_slice(&[0xFF, 0xD9]);
    b
}

#[test]
fn a_jpeg_of_too_many_scans_is_refused_before_its_decode() {
    let many = progressive_jpeg(crate::image_end::MAX_JPEG_SCANS + 100);
    assert!(header(&many).is_some());
    assert!(decode_scaled(&many, 16, 16).is_none());
    assert!(decode(&many, MAX_DECODED_IMAGE_BYTES).is_none());
    assert!(!decodes(&many));
    assert!(decode_within(&many, 16 << 20, MAX_DECODED_IMAGE_BYTES).is_none());
}

#[test]
fn a_png_over_the_limit_decodes_scaled_down_row_by_row() {
    let colour = |even: bool| {
        if even { [200, 100, 0] } else { [0, 50, 250] }
    };
    let blocks = RgbImage::from_fn(301, 200, |x, y| {
        image::Rgb(colour((x / 3 + y / 3).is_multiple_of(2)))
    });
    let png = encoded(&DynamicImage::ImageRgb8(blocks), ImageFormat::Png);
    let picture = decode_within(&png, 10_000, MAX_DECODED_IMAGE_BYTES).unwrap();
    assert_eq!((picture.width(), picture.height()), (101, 67));
    for (x, y, pixel) in picture.into_rgb8().enumerate_pixels() {
        assert_eq!(pixel.0, colour((x + y).is_multiple_of(2)), "{x}, {y}");
    }
    let picture = decode_within(&png, 301 * 200, MAX_DECODED_IMAGE_BYTES).unwrap();
    assert_eq!((picture.width(), picture.height()), (301, 200));
}

#[test]
fn the_format_of_a_name_is_its_extension() {
    for (name, format) in [
        ("OEBPS/images/chart.png", Some(ImageFormat::Png)),
        ("a/b/Scan.GIF", Some(ImageFormat::Gif)),
        ("cover.jpeg", Some(ImageFormat::Jpeg)),
        ("cover.jpg", Some(ImageFormat::Jpeg)),
        ("cover.webp", Some(ImageFormat::WebP)),
        ("cover.bmp", Some(ImageFormat::Bmp)),
        ("scan.tif", Some(ImageFormat::Tiff)),
        ("scan.tiff", Some(ImageFormat::Tiff)),
        ("images.png/picture", None),
        ("art.svg", None),
    ] {
        assert_eq!(format_of_name(name), format, "{name}");
    }
}

fn gif_of_frames(frames: usize) -> Vec<u8> {
    let mut b = b"GIF89a".to_vec();
    b.extend_from_slice(&[
        0xA0, 0x0F, 0xA0, 0x0F, 0x80, 0, 0, 0, 0, 0, 0xFF, 0xFF, 0xFF,
    ]);
    for _ in 0..frames {
        b.extend_from_slice(&[0x21, 0xF9, 0x04, 0, 0x0A, 0, 0, 0]);
        b.extend_from_slice(&[0x2C, 0, 0, 0, 0, 1, 0, 1, 0, 0, 0x02, 0x02, 0x44, 0x01, 0]);
    }
    b.push(0x3B);
    b
}

#[test]
fn a_book_image_shows_only_as_the_format_of_its_name_and_within_its_frames() {
    let png = encoded(&noise(20, 30), ImageFormat::Png);
    assert!(book_image_shows("OEBPS/images/chart.png", &png));
    assert!(book_image_shows("OEBPS/images/chart", &png));
    assert!(!book_image_shows("OEBPS/images/scan.gif", &png));
    let bmp = encoded(&noise(20, 30), ImageFormat::Bmp);
    assert!(!book_image_shows("OEBPS/images/chart.png", &bmp));
    assert!(book_image_shows("OEBPS/images/chart.bmp", &bmp));
    assert!(book_image_shows("frames.gif", &gif_of_frames(2)));
    assert!(!book_image_shows("frames.gif", &gif_of_frames(10)));
    assert!(book_image_shows("art.svg", b"<svg/>"));
}

fn lossless_webp_of_one_colour(side: u32) -> Vec<u8> {
    let mut b = b"RIFF\x14\0\0\0WEBPVP8L\x08\0\0\0\x2F".to_vec();
    b.extend_from_slice(&((side - 1) | (side - 1) << 14).to_le_bytes());
    b.extend_from_slice(&[0x88, 0x88, 0x08]);
    b
}

fn tiff_with_sides_of_the_type_ifd(side: u32) -> Vec<u8> {
    let mut b = encoded(&DynamicImage::new_luma8(20, 20), ImageFormat::Tiff);
    let first = le_u32(&b, 4).unwrap() as usize + 2;
    for at in [first, first + 12] {
        assert!(matches!(b[at..at + 2], [0, 1] | [1, 1]));
        b[at + 2] = 13;
        b[at + 8..at + 12].copy_from_slice(&side.to_le_bytes());
    }
    b
}

fn jpeg_with_a_stray_byte(side: u16) -> Vec<u8> {
    let mut b = encoded(&DynamicImage::new_luma8(20, 20), ImageFormat::Jpeg);
    let frame = b.windows(2).position(|w| w == [0xFF, 0xC0]).unwrap();
    b[frame + 5..frame + 7].copy_from_slice(&side.to_be_bytes());
    b[frame + 7..frame + 9].copy_from_slice(&side.to_be_bytes());
    b.insert(frame, 0);
    b
}

#[test]
fn a_book_image_over_the_limit_does_not_show_if_its_size_is_hard_to_find() {
    let decoder_size = |bytes: &[u8], format| {
        let reader = image::ImageReader::with_format(Cursor::new(bytes), format);
        reader.into_dimensions().unwrap()
    };
    for (name, bytes, format, side) in [
        (
            "a.webp",
            lossless_webp_of_one_colour(13_000),
            ImageFormat::WebP,
            13_000,
        ),
        (
            "a.tiff",
            tiff_with_sides_of_the_type_ifd(23_000),
            ImageFormat::Tiff,
            23_000,
        ),
        (
            "a.jpg",
            jpeg_with_a_stray_byte(23_000),
            ImageFormat::Jpeg,
            23_000,
        ),
    ] {
        assert_eq!(decoder_size(&bytes, format), (side, side), "{name}");
        assert!(!book_image_shows(name, &bytes), "{name}");
    }
}

#[test]
fn a_small_image_whose_size_is_hard_to_find_shows() {
    for (name, bytes) in [
        ("a.webp", lossless_webp_of_one_colour(20)),
        ("a.jpg", jpeg_with_a_stray_byte(20)),
    ] {
        let decoded = image::load_from_memory(&bytes).unwrap();
        assert_eq!((decoded.width(), decoded.height()), (20, 20), "{name}");
        assert!(book_image_shows(name, &bytes), "{name}");
    }
}

#[test]
fn the_size_of_a_file_tells_a_read_error_from_no_image() {
    let dir = tempfile::tempdir().unwrap();
    let text = dir.path().join("cover.jpg");
    std::fs::write(&text, b"not an image").unwrap();
    assert!(matches!(file_size(&text), Ok(None)));
    assert!(file_size(&dir.path().join("gone.jpg")).is_err());
    // On Windows the open of a folder fails.
    #[cfg(unix)]
    assert!(matches!(file_size(dir.path()), Ok(None)));
    // The memory file of this process opens and is a regular file, but its read at the start fails.
    #[cfg(target_os = "linux")]
    {
        let memory = std::path::PathBuf::from(format!("/proc/{}/mem", std::process::id()));
        assert!(file_size(&memory).is_err());
    }
}

#[test]
fn a_jpeg_that_only_the_full_decode_reads_decodes_over_the_pixel_limit_too() {
    let picture = RgbImage::from_pixel(100, 50, image::Rgb([40, 90, 160]));
    let mut jpeg = Vec::new();
    image::codecs::jpeg::JpegEncoder::new(&mut jpeg)
        .encode_image(&picture)
        .unwrap();
    let scan = jpeg.windows(2).position(|w| w == [0xFF, 0xDA]).unwrap();
    let length = usize::from(u16::from_be_bytes([jpeg[scan + 2], jpeg[scan + 3]]));
    // jpeg-decoder refuses a baseline scan with a successive approximation, zune-jpeg ignores it.
    jpeg[scan + 1 + length] = 1;
    assert!(matches!(jpeg_scaled(&jpeg, 100, 50, 10_000), Scaled::Other));
    let whole = decode_within(&jpeg, 10_000, MAX_DECODED_IMAGE_BYTES).unwrap();
    assert_eq!((whole.width(), whole.height()), (100, 50));
    let small = decode_within(&jpeg, 1_000, MAX_DECODED_IMAGE_BYTES)
        .expect("the larger JPEG decodes in full and then scales down");
    assert_eq!((small.width(), small.height()), (44, 22));
    assert!(decode_within(&jpeg, 1_000, 100 * 50 * 3 - 1).is_none());
}

#[test]
fn a_webp_whose_chunk_claims_more_bytes_than_the_file_has_no_turn() {
    let exif = b"MM\0\x2a\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01\0\x06\0\0\0\0\0\0";
    let mut webp = Vec::new();
    let mut encoder = image::codecs::webp::WebPEncoder::new_lossless(&mut webp);
    image::ImageEncoder::set_exif_metadata(&mut encoder, exif.to_vec()).unwrap();
    noise(3, 2).write_with_encoder(encoder).unwrap();
    assert_eq!(
        orientation_and_size(&webp),
        Some((Orientation::Rotate90, 2, 3))
    );
    let chunk = webp.windows(4).position(|kind| kind == b"EXIF").unwrap();
    webp[chunk + 4..chunk + 8].copy_from_slice(&u32::MAX.to_le_bytes());
    assert_eq!(
        orientation_and_size(&webp),
        Some((Orientation::NoTransforms, 3, 2))
    );
}
