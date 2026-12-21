//! The EPUB reader with hostile files: a cover that only starts like an image, a tall spine
//! image of 16 bits for each channel, two package files of one name, and a chapter that is
//! a MOBI file.

use std::io::Write;

use super::*;

use crate::test_zip::{file_of, stored_zip};

/// An EPUB 3 package of `OPS/content.opf` with the metadata `metadata`, the manifest
/// items `manifest`, and the spine `spine`.
fn package(metadata: &str, manifest: &str, spine: &str) -> Vec<u8> {
    format!(
        "<?xml version=\"1.0\"?><package xmlns=\"http://www.idpf.org/2007/opf\" version=\"3.0\"><metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\">{metadata}</metadata><manifest>{manifest}</manifest><spine>{spine}</spine></package>"
    )
    .into_bytes()
}

const CHAPTER_ITEM: &str =
    "<item id=\"c1\" href=\"ch1.xhtml\" media-type=\"application/xhtml+xml\"/>";

fn chapter(text: &str) -> Vec<u8> {
    format!("<html><body><p>{text}</p></body></html>").into_bytes()
}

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

/// A PNG of `width` x `height` black pixels of RGBA with 16 bits for each channel, whose
/// image data decodes.
fn png_of_zeros(width: u32, height: u32) -> Vec<u8> {
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut chunk = |kind: &[u8], data: &[u8]| {
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        let mut body = kind.to_vec();
        body.extend_from_slice(data);
        out.extend_from_slice(&body);
        out.extend_from_slice(&crc32(&body).to_be_bytes());
    };
    let mut header = Vec::new();
    header.extend_from_slice(&width.to_be_bytes());
    header.extend_from_slice(&height.to_be_bytes());
    header.extend_from_slice(&[16, 6, 0, 0, 0]);
    chunk(b"IHDR", &header);
    // Each row: a filter byte and 8 bytes for each pixel, all zeros.
    let row = vec![0u8; 1 + width as usize * 8];
    let mut zlib = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::fast());
    for _ in 0..height {
        zlib.write_all(&row).unwrap();
    }
    chunk(b"IDAT", &zlib.finish().unwrap());
    chunk(b"IEND", &[]);
    out
}

#[test]
fn a_cover_that_only_starts_like_a_gif_is_no_cover() {
    let script = b"GIF89a/*\0\0*/=1;alert('ZOO-COVER-SCRIPT');//<html><body><script>alert('ZOO-COVER-SCRIPT')</script></body></html>";
    let opf = package(
        "<dc:title>Gif Script</dc:title><meta name=\"cover\" content=\"cover\"/>",
        &format!("{CHAPTER_ITEM}<item id=\"cover\" href=\"cover.gif\" media-type=\"image/gif\"/>"),
        "<itemref idref=\"c1\"/>",
    );
    let file = file_of(&stored_zip(&[
        ("OPS/content.opf".into(), opf),
        ("OPS/ch1.xhtml".into(), chapter("ZOO-GIF-CHAPTER")),
        ("OPS/cover.gif".into(), script.to_vec()),
    ]));
    assert!(read_metadata(file.path()).unwrap().cover.is_none());
}

#[test]
fn a_tall_spine_of_16_bits_for_each_channel_is_no_spine_image() {
    // Exactly `MAX_COVER_PIXELS`, but 512 MiB when it decodes.
    let png = png_of_zeros(4096, 16384);
    assert!(image_too_large(&png));
    let opf = package(
        "<dc:title>Tall Spine</dc:title>",
        &format!(
            "{CHAPTER_ITEM}<item id=\"s\" href=\"images/spine.png\" media-type=\"image/png\"/>"
        ),
        "<itemref idref=\"c1\"/>",
    );
    let file = file_of(&stored_zip(&[
        ("OPS/content.opf".into(), opf),
        ("OPS/ch1.xhtml".into(), chapter("A chapter.")),
        ("OPS/images/spine.png".into(), png),
    ]));
    assert!(read_spine(file.path()).unwrap().is_none());
}

/// Changes each place of the name `from` to `to`, of the same length.
fn rename(bytes: &mut [u8], from: &str, to: &str) {
    let (from, to) = (from.as_bytes(), to.as_bytes());
    let mut at = 0;
    while let Some(found) = bytes[at..].windows(from.len()).position(|w| w == from) {
        let start = at + found;
        bytes[start..start + to.len()].copy_from_slice(to);
        at = start + to.len();
    }
}

#[test]
fn of_two_package_files_of_one_name_the_first_one_counts() {
    let honest = package(
        "<dc:title>Honest Title</dc:title><dc:creator>Zoo Author</dc:creator>",
        CHAPTER_ITEM,
        "<itemref idref=\"c1\"/>",
    );
    let other = package(
        "<dc:title>Other Title</dc:title><dc:creator>Someone Else</dc:creator>",
        "<item id=\"b\" href=\"b.xhtml\" media-type=\"application/xhtml+xml\"/>",
        "<itemref idref=\"b\"/>",
    );
    let mut bytes = stored_zip(&[
        ("OPS/content.opf".into(), honest),
        ("OPS/content.zzz".into(), other),
        ("OPS/ch1.xhtml".into(), chapter("The honest chapter.")),
        ("OPS/b.xhtml".into(), chapter("The other chapter.")),
    ]);
    rename(&mut bytes, "OPS/content.zzz", "OPS/content.opf");
    let file = file_of(&bytes);
    let meta = read_metadata(file.path()).unwrap();
    assert_eq!(meta.title.as_deref(), Some("Honest Title"));
    assert_eq!(meta.authors, ["Zoo Author"]);
    let text = extract_text(file.path()).unwrap();
    assert!(text.contains("The honest chapter."), "{text}");
    assert!(!text.contains("The other chapter."), "{text}");
}

#[test]
fn a_chapter_that_is_another_kind_of_file_gives_no_text() {
    let mut mobi = vec![0u8; 60];
    mobi[..11].copy_from_slice(b"Hidden Mobi");
    mobi.extend_from_slice(b"BOOKMOBI");
    mobi.extend_from_slice(&[0, 0, 0, 1]);
    let opf = package(
        "<dc:title>Binary Inside</dc:title>",
        &format!(
            "{CHAPTER_ITEM}<item id=\"c2\" href=\"ch2.xhtml\" media-type=\"application/xhtml+xml\"/>"
        ),
        "<itemref idref=\"c1\"/><itemref idref=\"c2\"/>",
    );
    let file = file_of(&stored_zip(&[
        ("OPS/content.opf".into(), opf),
        ("OPS/ch1.xhtml".into(), chapter("ZOO-REAL-CHAPTER")),
        ("OPS/ch2.xhtml".into(), mobi),
    ]));
    let text = extract_text(file.path()).unwrap();
    assert!(text.contains("ZOO-REAL-CHAPTER"), "{text}");
    assert!(!text.contains("BOOKMOBI"), "{text}");
}
