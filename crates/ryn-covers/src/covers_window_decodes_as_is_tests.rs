//! A small cover is its own thumbnail only if the window can decode it as it is: the window
//! decodes a picture in full with the `image` crate, which inflates the colour profile of a
//! PNG and keeps each of its text chunks. A cover of 0.5 MB with a colour profile of 500 MB
//! took 500 MB in the window.

use std::io::Write;

use ryn_api::{BookId, Timestamp};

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

fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let mut body = kind.to_vec();
    body.extend_from_slice(data);
    out.extend_from_slice(&body);
    out.extend_from_slice(&crc32(&body).to_be_bytes());
}

fn zlib(data: &[u8]) -> Vec<u8> {
    let mut encoder = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    encoder.write_all(data).unwrap();
    encoder.finish().unwrap()
}

/// A grey PNG of `width` x `height` pixels with the chunks `extra` between its header and
/// its image data.
fn grey_png(width: u32, height: u32, extra: &[(&[u8; 4], Vec<u8>)]) -> Vec<u8> {
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut header = Vec::new();
    header.extend_from_slice(&width.to_be_bytes());
    header.extend_from_slice(&height.to_be_bytes());
    header.extend_from_slice(&[8, 0, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &header);
    for (kind, data) in extra {
        chunk(&mut out, kind, data);
    }
    let mut rows = Vec::new();
    for _ in 0..height {
        rows.push(0);
        rows.extend(std::iter::repeat_n(0x80u8, width as usize));
    }
    chunk(&mut out, b"IDAT", &zlib(&rows));
    chunk(&mut out, b"IEND", &[]);
    out
}

/// A colour profile of 16 MiB of zeros: about 16 KB in the file.
fn profile() -> (&'static [u8; 4], Vec<u8>) {
    let mut data = b"zoo profile\0\0".to_vec();
    data.extend(zlib(&vec![0u8; 16 << 20]));
    (b"iCCP", data)
}

fn texts(count: usize) -> Vec<(&'static [u8; 4], Vec<u8>)> {
    vec![(b"tEXt", b"Comment\0zoo".to_vec()); count]
}

/// Checks that `picture` is a thumbnail that the core wrote for `cover`, of `width` x
/// `height` pixels, that the window can decode as it is.
fn assert_clean_thumbnail(picture: Option<PathBuf>, cover: &Path, width: u32, height: u32) {
    let picture = picture.expect("a picture for the window");
    assert_ne!(picture, cover);
    let bytes = fs::read(&picture).unwrap();
    assert!(raster::window_decodes_as_is(&bytes));
    let header = raster::header(&bytes).unwrap();
    assert_eq!((header.width, header.height), (width, height));
}

#[test]
fn a_small_png_cover_with_a_colour_profile_gets_a_thumbnail_of_its_own_size() {
    let dir = tempfile::tempdir().unwrap();
    let thumbs = dir.path().join("thumbs");
    // Less than 1.5 times the grid box: before the rule, the cover was its own thumbnail.
    let cover = dir.path().join("0123456789abcdef.png");
    fs::write(&cover, grey_png(300, 450, &[profile()])).unwrap();
    assert_eq!(thumbnail_size(300, 450, GRID), None);
    assert_clean_thumbnail(checked_thumbnail(&thumbs, &cover, GRID), &cover, 300, 450);
    // The hostile cover: 600 x 900 pixels, its own thumbnail on the book screen.
    let book = dir.path().join("fedcba9876543210.png");
    fs::write(&book, grey_png(600, 900, &[profile()])).unwrap();
    assert_eq!(thumbnail_size(600, 900, BOOK), None);
    let book_thumbs = dir.path().join("book");
    assert_clean_thumbnail(
        checked_thumbnail(&book_thumbs, &book, BOOK),
        &book,
        600,
        900,
    );
}

#[test]
fn a_small_png_cover_with_many_text_chunks_gets_a_thumbnail_of_its_own_size() {
    let dir = tempfile::tempdir().unwrap();
    let thumbs = dir.path().join("thumbs");
    let cover = dir.path().join("0123456789abcdef.png");
    let count = raster::MAX_KEPT_PNG_CHUNKS * 10;
    fs::write(&cover, grey_png(300, 450, &texts(count))).unwrap();
    assert_clean_thumbnail(checked_thumbnail(&thumbs, &cover, GRID), &cover, 300, 450);
}

#[test]
fn a_small_png_cover_that_the_window_decodes_as_it_is_stays_its_own_thumbnail() {
    let dir = tempfile::tempdir().unwrap();
    let thumbs = dir.path().join("thumbs");
    let cover = dir.path().join("0123456789abcdef.png");
    fs::write(&cover, grey_png(300, 450, &texts(2))).unwrap();
    assert_eq!(
        checked_thumbnail(&thumbs, &cover, GRID),
        Some(cover.clone())
    );
}

fn row(cover: &Path) -> BookRow {
    BookRow {
        id: BookId(1),
        title: "The Left Hand of Darkness".into(),
        authors: vec!["Ursula K. Le Guin".into()],
        series: None,
        status: None,
        shelves: Vec::new(),
        rating: None,
        percent_read: None,
        last_read: None,
        date_added: Timestamp(1),
        languages: Vec::new(),
        formats: Vec::new(),
        readable: true,
        cover_path: Some(cover.to_owned()),
        thumb_path: None,
        highlights: 0,
        notes: 0,
        reviewed: false,
        series_group: None,
    }
}

#[test]
fn an_index_file_from_before_the_rule_is_not_trusted() {
    let dir = tempfile::tempdir().unwrap();
    let cover = dir.path().join("0123456789abcdef.png");
    fs::write(&cover, grey_png(300, 450, &[profile()])).unwrap();
    let thumbs = dir.path().join("thumbs");
    fs::create_dir_all(&thumbs).unwrap();
    // The form before the rule: the cover as its own thumbnail.
    let since = modified(&thumbs)
        .unwrap()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap();
    fs::write(
        index_file(&thumbs),
        format!(
            "thumbs-3 {} {}\n0123456789abcdef\t\n",
            since.as_secs(),
            since.subsec_nanos()
        ),
    )
    .unwrap();
    let mut rows = [row(&cover)];
    add_thumbnails(&thumbs, rows.iter_mut(), &KnownThumbs::default());
    let picture = rows[0].thumb_path.clone();
    assert_clean_thumbnail(picture, &cover, 300, 450);
}
