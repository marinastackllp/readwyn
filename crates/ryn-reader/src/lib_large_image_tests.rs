use super::*;

use std::io::Write;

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
    assert_eq!(folder_files(&images), 0);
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

#[test]
fn a_tall_image_shows_within_the_largest_side_of_the_window() {
    let strip = ::image::GrayImage::from_fn(100, 20_000, |_, y| {
        ::image::Luma([if y < 10_000 { 40 } else { 200 }])
    });
    let mut png = std::io::Cursor::new(Vec::new());
    strip.write_to(&mut png, ::image::ImageFormat::Png).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let book = book_with_picture(dir.path(), &png.into_inner());
    let doc = ReaderDoc::open(&book, &dir.path().join("img")).unwrap();
    let budget = Cell::new(MAX_CHAPTER_IMAGE_BYTES);
    let info = doc.image("c0.xhtml", "pic.png", &budget).unwrap();
    assert_eq!((info.width, info.height), (Some(100), Some(20_000)));
    let shown = ::image::open(&info.path).unwrap().into_luma8();
    assert_eq!(shown.dimensions(), (82, 16_384));
    assert_eq!(shown.get_pixel(40, 8_000).0, [40]);
    assert_eq!(shown.get_pixel(40, 8_400).0, [200]);
}
