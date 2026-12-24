use super::svg_image_tests::book_with_image;
use super::*;

fn size(name: &str, media_type: &str, image: &[u8]) -> (Option<u32>, Option<u32>) {
    let dir = tempfile::tempdir().unwrap();
    let book = book_with_image(dir.path(), name, media_type, image);
    let doc = ReaderDoc::open(&book, &dir.path().join("img")).unwrap();
    let budget = Cell::new(MAX_CHAPTER_IMAGE_BYTES);
    let info = doc.image("c0.xhtml", name, &budget).unwrap();
    (info.width, info.height)
}

#[test]
fn a_jpeg_with_filler_bytes_before_a_marker_has_its_size() {
    let plain = ryn_fixtures::books::cover_jpeg([1, 2, 3], [4, 5, 6]);
    let expected = size("a.jpg", "image/jpeg", &plain);
    assert!(expected.0.is_some_and(|width| width > 0));
    assert!(expected.1.is_some_and(|height| height > 0));
    for filler in [&[0xFF][..], &[0xFF, 0x00], &[0xFF, 0x00, 0xFF, 0x00]] {
        let image = [&plain[..2], filler, &plain[2..]].concat();
        assert_eq!(size("a.jpg", "image/jpeg", &image), expected, "{filler:?}");
    }
}

#[test]
fn a_png_and_a_gif_have_their_size() {
    let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
    png.extend(640u32.to_be_bytes());
    png.extend(480u32.to_be_bytes());
    assert_eq!(size("a.png", "image/png", &png), (Some(640), Some(480)));
    let gif = b"GIF89a\x20\x00\x10\x00";
    assert_eq!(size("a.gif", "image/gif", gif), (Some(32), Some(16)));
}
