//! An image of a chapter that takes more than `ryn_formats::MAX_DECODED_IMAGE_BYTES` when
//! it decodes does not go into the image folder of the book (`docs/security.md`): the
//! window would decode it.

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

/// A PNG of `width` x `height` pixels of RGBA with 16 bits for each channel. Its data is
/// an empty zlib stream: only its header reads.
fn png_header(width: u32, height: u32) -> Vec<u8> {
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
    chunk(b"IDAT", &[0x78, 0x9C, 0x03, 0x00, 0x00, 0x00, 0x00, 0x01]);
    chunk(b"IEND", &[]);
    out
}

#[test]
fn an_image_that_takes_too_much_memory_when_it_decodes_does_not_show() {
    let dir = tempfile::tempdir().unwrap();
    let book = book_with_picture(dir.path(), &png_header(8000, 8000));
    let images = dir.path().join("img");
    let doc = ReaderDoc::open(&book, &images).unwrap();
    let budget = Cell::new(MAX_CHAPTER_IMAGE_BYTES);
    assert_eq!(doc.image("c0.xhtml", "pic.png", &budget), None);
    assert!(!images.join("pic.png").exists());
}

#[test]
fn a_small_image_with_16_bits_for_each_channel_shows() {
    let dir = tempfile::tempdir().unwrap();
    let book = book_with_picture(dir.path(), &png_header(100, 100));
    let images = dir.path().join("img");
    let doc = ReaderDoc::open(&book, &images).unwrap();
    let budget = Cell::new(MAX_CHAPTER_IMAGE_BYTES);
    assert!(doc.image("c0.xhtml", "pic.png", &budget).is_some());
}
