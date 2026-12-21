use super::*;

#[test]
fn a_length_rounds_to_three_digits() {
    assert_eq!(Length::Words(316_059).label(), "About 316,000 words");
    assert_eq!(Length::Words(1_234_567).label(), "About 1,230,000 words");
    assert_eq!(Length::Words(12_351).label(), "About 12,400 words");
    assert_eq!(Length::Words(1_000).label(), "About 1,000 words");
    assert_eq!(Length::Words(999_999).label(), "About 1,000,000 words");
}

#[test]
fn a_short_text_counts_exactly() {
    assert_eq!(Length::Words(999).label(), "999 words");
    assert_eq!(Length::Words(1).label(), "1 word");
    assert_eq!(Length::Words(0).label(), "0 words");
}

#[test]
fn a_comic_counts_its_pages() {
    assert_eq!(Length::Pages(1).label(), "1 page");
    assert_eq!(Length::Pages(1200).label(), "1,200 pages");
}

#[test]
fn a_language_code_gets_its_name() {
    assert_eq!(language("en").as_deref(), Some("English"));
    assert_eq!(language("en-GB").as_deref(), Some("English"));
    assert_eq!(language("EN_us").as_deref(), Some("English"));
    assert_eq!(language("ta").as_deref(), Some("Tamil"));
    assert_eq!(language("tlh").as_deref(), Some("tlh"));
    assert_eq!(language("und"), None);
    assert_eq!(language(" "), None);
}

#[test]
fn a_kindle_file_names_its_kind() {
    let label = |name: &str| format_label(Path::new(name), Format::Mobi);
    assert_eq!(label("a.azw3"), "AZW3");
    assert_eq!(label("a.AZW"), "AZW");
    assert_eq!(label("a.prc"), "PRC");
    assert_eq!(label("a.mobi"), "MOBI");
    assert_eq!(label("no-extension"), "MOBI");
    assert_eq!(format_label(Path::new("a.azw3"), Format::Epub), "EPUB");
}

#[test]
fn a_value_of_a_file_becomes_one_short_line() {
    assert_eq!(clean(" A\n\ttitle\u{7}  here "), "A title here");
    assert_eq!(clean(&"x".repeat(5000)).chars().count(), MAX_LABEL);
}

#[test]
fn a_title_of_spaces_gives_the_file_name() {
    let meta = EmbeddedMetadata {
        title: Some(" \n ".to_owned()),
        ..EmbeddedMetadata::default()
    };
    let preview = preview_of(meta, Path::new("/x/My book.epub"), Format::Epub, 1, None);
    assert_eq!(preview.title, "My book");
}

fn png_chunk(kind: &[u8; 4], data: &[u8]) -> Vec<u8> {
    let mut crc = !0u32;
    for byte in kind.iter().chain(data) {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xedb8_8320 & (crc & 1).wrapping_neg());
        }
    }
    let mut chunk = (data.len() as u32).to_be_bytes().to_vec();
    chunk.extend(kind);
    chunk.extend(data);
    chunk.extend((!crc).to_be_bytes());
    chunk
}

/// The start of a PNG file: all that a size check reads.
fn png_header(width: u32, height: u32) -> Vec<u8> {
    let mut header = width.to_be_bytes().to_vec();
    header.extend(height.to_be_bytes());
    header.extend([8, 6, 0, 0, 0]);
    let mut bytes = b"\x89PNG\r\n\x1a\n".to_vec();
    bytes.extend(png_chunk(b"IHDR", &header));
    bytes.extend(png_chunk(b"IDAT", &[0; 16]));
    bytes
}

#[test]
fn a_cover_is_usable_only_as_an_image_within_the_limit() {
    assert!(usable_cover(&png_header(8192, 8192)));
    assert!(!usable_cover(&png_header(8193, 8192)));
    assert!(!usable_cover(b"no image"));
    assert!(!usable_cover(b""));
}

#[test]
fn the_rows_say_the_size_and_leave_out_a_missing_length() {
    let preview = Preview {
        format: "EPUB".to_owned(),
        size: 1_800_000,
        publisher: Some("W. W. Norton".to_owned()),
        ..Preview::default()
    };
    assert_eq!(
        preview.rows(),
        [
            ("Format", "EPUB · 1.8 MB".to_owned()),
            ("Publisher", "W. W. Norton".to_owned()),
        ]
    );
}

#[test]
fn the_authors_share_one_line() {
    let preview = Preview {
        authors: vec!["A B".to_owned(), "C\nD".to_owned()],
        ..Preview::default()
    };
    assert_eq!(preview.author_line().as_deref(), Some("A B, C D"));
    assert_eq!(Preview::default().author_line(), None);
}

/// An image of `width` x `height` pixels in `format`, from the encoder of the `image` crate.
fn encoded(format: image::ImageFormat, width: u32, height: u32) -> Vec<u8> {
    let mut out = std::io::Cursor::new(Vec::new());
    image::DynamicImage::new_rgb8(width, height)
        .write_to(&mut out, format)
        .expect("the image encodes");
    out.into_inner()
}

/// The extension read the size of a cover with the `image` crate, whose build had the
/// decoders of these six formats. The header reader keeps each of them.
#[test]
fn a_cover_is_usable_in_each_format_that_the_extension_read() {
    use image::ImageFormat::{Bmp, Gif, Jpeg, Png, Tiff, WebP};
    for format in [Jpeg, Png, Gif, WebP, Bmp, Tiff] {
        assert!(usable_cover(&encoded(format, 30, 40)), "{format:?}");
    }
}

/// A comic without
/// `ComicInfo.xml` takes its title from the name of the file, and the name holds U+202E,
/// U+200B, and U+FEFF. The preview shows the title under the clean text rule.
#[test]
fn sec_a_title_from_the_file_name_has_no_hidden_or_direction_characters() {
    let name = "/x/Invoice \u{202E}gpj\u{200B}.exe\u{FEFF}.cbz";
    let preview = preview_of(
        EmbeddedMetadata::default(),
        Path::new(name),
        Format::Cbz,
        1,
        None,
    );
    assert_eq!(preview.title, "Invoice gpj.exe");
}
