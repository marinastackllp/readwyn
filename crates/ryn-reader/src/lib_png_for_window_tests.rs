//! An image of a chapter goes into the image folder of the book without the chunks that
//! the window keeps beside the pixels (`ryn_formats::raster::png_for_window`,
//! `docs/security.md`): the window inflates the colour profile of a PNG and keeps each of
//! its text chunks. A PNG of 0.5 MB with a profile of 500 MB took 500 MB in the window.

use super::*;

use std::io::Write;

/// Writes an EPUB of one chapter, `c0.xhtml`, that shows the image `pic.png` with the
/// bytes `png`, into `dir`.
fn book_with_picture(dir: &Path, png: &[u8]) -> PathBuf {
    let path = dir.join("book.epub");
    let mut zip = zip::ZipWriter::new(fs::File::create(&path).unwrap());
    let options = zip::write::SimpleFileOptions::default();
    let package = "<package version=\"3.0\"><manifest>\
        <item id=\"c0\" href=\"c0.xhtml\" media-type=\"application/xhtml+xml\"/>\
        <item id=\"pic\" href=\"pic.png\" media-type=\"image/png\"/>\
        </manifest><spine><itemref idref=\"c0\"/></spine></package>";
    let chapter = "<html><body><p>Text<img src=\"pic.png\" alt=\"p\"/></p></body></html>";
    let entries: [(&str, &[u8]); 4] = [
        (
            "META-INF/container.xml",
            b"<container><rootfiles><rootfile full-path=\"c.opf\" \
              media-type=\"application/oebps-package+xml\"/></rootfiles></container>",
        ),
        ("c.opf", package.as_bytes()),
        ("c0.xhtml", chapter.as_bytes()),
        ("pic.png", png),
    ];
    for (name, content) in entries {
        zip.start_file(name, options).unwrap();
        zip.write_all(content).unwrap();
    }
    zip.finish().unwrap();
    path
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

/// An empty zlib stream.
const EMPTY_ZLIB: [u8; 8] = [0x78, 0x9C, 0x03, 0x00, 0x00, 0x00, 0x00, 0x01];

/// A PNG of 10 x 10 grey pixels whose data is an empty zlib stream, with a colour profile
/// if `profile` is set.
fn png(profile: bool) -> Vec<u8> {
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut chunk = |kind: &[u8], data: &[u8]| {
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        let mut body = kind.to_vec();
        body.extend_from_slice(data);
        out.extend_from_slice(&body);
        out.extend_from_slice(&crc32(&body).to_be_bytes());
    };
    let mut header = Vec::new();
    header.extend_from_slice(&10u32.to_be_bytes());
    header.extend_from_slice(&10u32.to_be_bytes());
    header.extend_from_slice(&[8, 0, 0, 0, 0]);
    chunk(b"IHDR", &header);
    if profile {
        let mut data = b"zoo profile\0\0".to_vec();
        data.extend_from_slice(&EMPTY_ZLIB);
        chunk(b"iCCP", &data);
    }
    chunk(b"IDAT", &EMPTY_ZLIB);
    chunk(b"IEND", &[]);
    out
}

#[test]
fn a_png_with_a_colour_profile_goes_to_the_image_folder_without_it() {
    let dir = tempfile::tempdir().unwrap();
    let book = book_with_picture(dir.path(), &png(true));
    let images = dir.path().join("img");
    let doc = ReaderDoc::open(&book, &images).unwrap();
    let budget = Cell::new(MAX_CHAPTER_IMAGE_BYTES);
    let info = doc.image("c0.xhtml", "pic.png", &budget).unwrap();
    assert_eq!((info.width, info.height), (Some(10), Some(10)));
    assert_eq!(fs::read(&info.path).unwrap(), png(false));
}

#[test]
fn a_png_without_a_colour_profile_keeps_its_bytes() {
    let dir = tempfile::tempdir().unwrap();
    let book = book_with_picture(dir.path(), &png(false));
    let images = dir.path().join("img");
    let doc = ReaderDoc::open(&book, &images).unwrap();
    let budget = Cell::new(MAX_CHAPTER_IMAGE_BYTES);
    let info = doc.image("c0.xhtml", "pic.png", &budget).unwrap();
    assert_eq!(fs::read(&info.path).unwrap(), png(false));
}
