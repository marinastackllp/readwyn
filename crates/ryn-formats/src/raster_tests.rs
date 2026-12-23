//! The header of a raster image and its decodes: the size comes from the header alone,
//! a PNG decodes without its colour profile and its text chunks, a GIF frame outside its
//! logical screen is clipped, a cut or mislabelled image does not decode, a JPEG of CMYK
//! decodes at a scale, a JPEG of too many scans is refused, and a large PNG decodes scaled
//! down row by row.

use std::io::Write;

use super::*;

/// The CRC-32 of a PNG chunk.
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

/// A grey PNG of `width` x `height` pixels of the value `grey`, with `extra` chunks
/// between its header and its image data.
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
    // A colour profile whose chunk has a wrong checksum: a decoder that reads the chunks
    // before the image data fails on it, the header alone does not.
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
    // 16 MiB of profile, and a limit of 1 MiB for the decode.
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
    // The header still reads: only a decode shows the cut.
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

/// A GIF with a logical screen of `screen` x `screen` pixels and one frame of `frame` x
/// `frame` pixels at the top left, of the colour 1 of its palette.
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
    // The header does not bound the decode of the frame.
    assert_eq!(decoded_bytes(&gif), Some(u64::MAX));
    let picture = decode_within(&gif, 16 << 20).unwrap().into_rgba8();
    assert_eq!(picture.dimensions(), (1, 1));
    assert_eq!(picture.get_pixel(0, 0).0, [200, 100, 50, 255]);
    assert!(first_frame_decodes(&gif));
    // The control: a frame within its screen.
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
}

/// A baseline JPEG of CMYK of `side` x `side` pixels with an Adobe marker: each block is
/// one DC code and one EOB code of 1 bit each, so all of its pixels have one colour.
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
    // 1/8 of 512 x 512, as RGB: the full image is never decoded.
    assert_eq!((image.width(), image.height()), (64, 64));
    assert_eq!(image.color(), image::ColorType::Rgb8);
    assert!(decodes(&jpeg));
}

/// A grey progressive JPEG of 16 x 16 pixels with one DC scan and `scans` scans of the
/// first band of AC coefficients.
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
    assert!(decode_within(&many, 16 << 20).is_none());
}

#[test]
fn a_png_over_the_limit_decodes_scaled_down_row_by_row() {
    let png = grey_png(300, 200, 200, &[]);
    let picture = decode_within(&png, 10_000).unwrap();
    // Blocks of 3 x 3 pixels: 100 x 67 pixels, at most 10,000.
    assert_eq!((picture.width(), picture.height()), (100, 67));
    let grey = picture.into_luma8();
    assert!(grey.pixels().all(|p| p.0 == [200]));
    // A picture within the limit decodes as it is.
    let picture = decode_within(&png, 60_000).unwrap();
    assert_eq!((picture.width(), picture.height()), (300, 200));
    assert_eq!(scale_step(300, 200, 10_000), Some(3));
    assert_eq!(scale_step(12_000, 12_000, 16 << 20), Some(3));
}

#[test]
fn the_format_of_a_name_is_its_extension() {
    assert_eq!(
        format_of_name("OEBPS/images/chart.png"),
        Some(ImageFormat::Png)
    );
    assert_eq!(format_of_name("a/b/Scan.GIF"), Some(ImageFormat::Gif));
    assert_eq!(format_of_name("cover.jpeg"), Some(ImageFormat::Jpeg));
    assert_eq!(format_of_name("images.png/picture"), None);
    assert_eq!(format_of_name("art.svg"), None);
}

/// A GIF of a logical screen of 4000 x 4000 pixels and `frames` frames of 1 x 1 pixel.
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
    // A PNG named as a GIF, and a BMP named as a PNG.
    assert!(!book_image_shows("OEBPS/images/scan.gif", &png));
    let bmp = encoded(&noise(20, 30), ImageFormat::Bmp);
    assert!(!book_image_shows("OEBPS/images/chart.png", &bmp));
    assert!(book_image_shows("OEBPS/images/chart.bmp", &bmp));
    // Each frame of an animation decodes on the whole screen: 64 MB each.
    assert!(book_image_shows("frames.gif", &gif_of_frames(2)));
    assert!(!book_image_shows("frames.gif", &gif_of_frames(10)));
    // Bytes that are no raster image are judged by their own check.
    assert!(book_image_shows("art.svg", b"<svg/>"));
}

/// The size of an image file: a file that does not open or whose read fails gives the error
/// of the system, so that a caller never takes a disk error for an image without a size.
/// A file that is no image gives no size.
#[test]
fn the_size_of_a_file_tells_a_read_error_from_no_image() {
    let dir = tempfile::tempdir().unwrap();
    let text = dir.path().join("cover.jpg");
    std::fs::write(&text, b"not an image").unwrap();
    assert!(matches!(file_size(&text), Ok(None)));
    assert!(file_size(&dir.path().join("gone.jpg")).is_err());
    // A folder is no regular file: no size, and no error. On Windows the open of a folder
    // fails, and the error is the answer.
    #[cfg(unix)]
    assert!(matches!(file_size(dir.path()), Ok(None)));
    // The memory file of this process opens and is a regular file; its read at the start
    // fails with an error of the system (Linux).
    #[cfg(target_os = "linux")]
    {
        let memory = std::path::PathBuf::from(format!("/proc/{}/mem", std::process::id()));
        assert!(file_size(&memory).is_err());
    }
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
