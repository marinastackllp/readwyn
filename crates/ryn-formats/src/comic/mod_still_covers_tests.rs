//! The cover of a comic and the still picture of an animated page: the window decodes
//! each frame of an animation, and a cover in full.

use super::*;
use std::io::Cursor;

/// An animated GIF of `frames` frames of `width` x `height` pixels.
fn animated_gif(width: u32, height: u32, frames: u8) -> Vec<u8> {
    use ::image::codecs::gif::GifEncoder;
    use ::image::{Delay, Frame, Rgba, RgbaImage};
    let mut out = Vec::new();
    {
        let mut encoder = GifEncoder::new(&mut out);
        let frames = (0..frames).map(|k| {
            let buffer =
                RgbaImage::from_pixel(width, height, Rgba([k.wrapping_mul(50), 0, 0, 255]));
            Frame::from_parts(buffer, 0, 0, Delay::from_numer_denom_ms(100, 1))
        });
        encoder.encode_frames(frames).unwrap();
    }
    out
}

/// The header of a PNG of `width` x `height` pixels of RGBA with `depth` bits for each
/// channel.
fn png_header(width: u32, height: u32, depth: u8) -> Vec<u8> {
    let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
    png.extend(width.to_be_bytes());
    png.extend(height.to_be_bytes());
    png.extend([depth, 6, 0, 0, 0, 0, 0, 0, 0]);
    png
}

fn cbz(dir: &Path, cover: Vec<u8>, cover_name: &str) -> PathBuf {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    zip.start_file(cover_name, options).unwrap();
    zip.write_all(&cover).unwrap();
    zip.start_file("002.jpg", options).unwrap();
    zip.write_all(&image::tests::jpeg_header(800, 1200, 0xC0, 0))
        .unwrap();
    let bytes = zip.finish().unwrap().into_inner();
    let path = dir.join("comic.cbz");
    std::fs::write(&path, bytes).unwrap();
    path
}

#[test]
fn an_animated_gif_gives_the_png_of_its_first_frame() {
    let gif = animated_gif(40, 60, 5);
    assert!(is_animated(&gif));
    let png = still_frame(&gif).expect("a still picture");
    assert!(png.starts_with(b"\x89PNG"));
    let decoded = ::image::load_from_memory(&png).unwrap().into_rgba8();
    assert_eq!(decoded.dimensions(), (40, 60));
    // The frames have the red 0, 50, 100, 150, and 200.
    let red = decoded.get_pixel(0, 0).0[0];
    assert!(red < 25, "the first frame, not a later one: red {red}");
}

#[test]
fn a_still_gif_has_no_still_picture() {
    let gif = animated_gif(40, 60, 1);
    assert!(!is_animated(&gif));
    assert_eq!(still_frame(&gif), None);
}

/// An animated first page: the cover of a comic whose first
/// page is an animated GIF is the still picture of its first frame.
#[test]
fn sec_the_cover_of_an_animated_first_page_is_a_still_png() {
    let dir = tempfile::tempdir().unwrap();
    let path = cbz(dir.path(), animated_gif(40, 60, 30), "001.gif");
    let scanned = scan(&path, Format::Cbz).unwrap();
    let cover = scanned.cover.expect("a cover");
    assert_eq!(cover.extension, "png");
    assert!(!is_animated(&cover.bytes));
    assert!(cover.bytes.starts_with(b"\x89PNG"));
}

/// A PNG of 8,000 x 8,000 pixels with
/// 16 bits for each channel takes 512 MB when it decodes. It is no cover.
#[test]
fn sec_a_cover_over_the_decoded_bytes_is_no_cover() {
    let dir = tempfile::tempdir().unwrap();
    let path = cbz(dir.path(), png_header(8000, 8000, 16), "001.png");
    let scanned = scan(&path, Format::Cbz).unwrap();
    assert!(scanned.cover.is_none());
    assert_eq!(scanned.pages.len(), 2, "the pages stay");

    let path = cbz(dir.path(), png_header(800, 1200, 16), "001.png");
    let scanned = scan(&path, Format::Cbz).unwrap();
    assert!(scanned.cover.is_some(), "a small deep PNG is a cover");
}
