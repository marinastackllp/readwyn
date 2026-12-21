//! The MOBI reader with hostile files: a PalmDOC record of back references, a count of text
//! records past the records, covers that are no images or that claim too many pixels, and
//! 200,000 authors.

use super::*;
use crate::epub::MAX_METADATA_LIST;

/// A Palm database of type BOOKMOBI with `records`.
fn database(records: &[Vec<u8>]) -> Vec<u8> {
    let mut out = vec![0u8; 78];
    out[..8].copy_from_slice(b"Zoo Book");
    out[60..68].copy_from_slice(b"BOOKMOBI");
    out[76..78].copy_from_slice(&(records.len() as u16).to_be_bytes());
    let mut offset = 78 + records.len() * 8;
    for record in records {
        out.extend((offset as u32).to_be_bytes());
        out.extend([0; 4]);
        offset += record.len();
    }
    for record in records {
        out.extend(record);
    }
    out
}

/// Record 0: the PalmDOC header, a MOBI header of 232 bytes in UTF-8, and these EXTH
/// entries.
fn record0(
    compression: u16,
    text_length: u32,
    text_records: u16,
    first_image: u32,
    exth: &[(u32, &[u8])],
) -> Vec<u8> {
    let mut r = vec![0u8; 16 + 232];
    r[0..2].copy_from_slice(&compression.to_be_bytes());
    r[4..8].copy_from_slice(&text_length.to_be_bytes());
    r[8..10].copy_from_slice(&text_records.to_be_bytes());
    r[10..12].copy_from_slice(&4096u16.to_be_bytes());
    r[16..20].copy_from_slice(b"MOBI");
    r[20..24].copy_from_slice(&232u32.to_be_bytes());
    r[0x1C..0x20].copy_from_slice(&palm::ENCODING_UTF8.to_be_bytes());
    r[0x24..0x28].copy_from_slice(&6u32.to_be_bytes());
    for at in [0x50usize, 0x70, 0xA8] {
        r[at..at + 4].copy_from_slice(&NO_INDEX.to_be_bytes());
    }
    r[0x6C..0x70].copy_from_slice(&first_image.to_be_bytes());
    r[0x80..0x84].copy_from_slice(&0x40u32.to_be_bytes());
    let mut block = Vec::new();
    for (kind, data) in exth {
        block.extend(kind.to_be_bytes());
        block.extend(((data.len() + 8) as u32).to_be_bytes());
        block.extend(*data);
    }
    r.extend(b"EXTH");
    r.extend(((block.len() + 12) as u32).to_be_bytes());
    r.extend((exth.len() as u32).to_be_bytes());
    r.extend(block);
    r
}

fn png(width: u32, height: u32) -> Vec<u8> {
    let mut out = Vec::new();
    image::RgbImage::new(width, height)
        .write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png)
        .unwrap();
    out
}

fn gif(width: u32, height: u32) -> Vec<u8> {
    let mut out = Vec::new();
    image::RgbaImage::new(width, height)
        .write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Gif)
        .unwrap();
    out
}

/// A book of one text record whose first image record is `cover`, named as the cover by
/// EXTH 201.
fn book_with_cover(cover: Vec<u8>) -> Vec<u8> {
    let text = b"<p>Zoo text.</p>".to_vec();
    let r0 = record0(
        1,
        text.len() as u32,
        1,
        2,
        &[(503, b"Zoo Book"), (201, &0u32.to_be_bytes())],
    );
    database(&[r0, text, cover, palm::END_OF_FILE.to_vec()])
}

#[test]
fn sec_a_palmdoc_record_of_back_references_is_refused() {
    // Ten literal bytes, then back references of 10 bytes at distance 1: 2 bytes of
    // input give 10 bytes of text, so this record of 400 KB asks for 2 MB.
    let mut input = b"aaaaaaaaaa".to_vec();
    for _ in 0..200_000 {
        input.extend([0x80, 0x0F]);
    }
    assert!(palmdoc_decompress(&input).is_err());
    // A record that stays within the limit still decompresses.
    let mut small = b"aaaaaaaaaa".to_vec();
    for _ in 0..1_000 {
        small.extend([0x80, 0x0F]);
    }
    assert_eq!(palmdoc_decompress(&small).unwrap().len(), 10_010);
}

#[test]
fn sec_a_count_of_text_records_past_the_records_keeps_the_text() {
    let text = b"<p>Zoo text.</p>".to_vec();
    // The header names 5 text records; the file has one and the end-of-file record.
    let data = database(&[
        record0(1, 0, 5, NO_INDEX, &[(503, b"Zoo Book")]),
        text.clone(),
        palm::END_OF_FILE.to_vec(),
    ]);
    let mobi = Mobi::parse(&data).unwrap();
    assert_eq!(mobi.raw_text().unwrap(), text);
    // Without the end-of-file record, the list of records ends the text.
    let data = database(&[
        record0(1, 0, 5, NO_INDEX, &[(503, b"Zoo Book")]),
        text.clone(),
    ]);
    let mobi = Mobi::parse(&data).unwrap();
    assert_eq!(mobi.raw_text().unwrap(), text);
}

#[test]
fn a_book_without_its_first_text_record_has_no_text() {
    let data = database(&[record0(1, 0, 1, NO_INDEX, &[(503, b"Zoo Book")])]);
    let mobi = Mobi::parse(&data).unwrap();
    assert!(mobi.raw_text().is_err());
    // The metadata stays readable.
    assert_eq!(mobi.metadata().unwrap().title.as_deref(), Some("Zoo Book"));
}

#[test]
fn sec_a_cover_that_claims_too_many_pixels_is_no_cover() {
    // A real PNG of 16 x 16 pixels whose header claims 100,000 x 100,000.
    let mut claimed = png(16, 16);
    claimed[16..20].copy_from_slice(&100_000u32.to_be_bytes());
    claimed[20..24].copy_from_slice(&100_000u32.to_be_bytes());
    let data = book_with_cover(claimed);
    let meta = Mobi::parse(&data).unwrap().metadata().unwrap();
    assert_eq!(meta.cover, None);
    assert_eq!(meta.title.as_deref(), Some("Zoo Book"));
    // The same image with its true size is the cover.
    let data = book_with_cover(png(16, 16));
    let meta = Mobi::parse(&data).unwrap().metadata().unwrap();
    assert_eq!(meta.cover.map(|c| c.extension), Some("png".to_owned()));
}

#[test]
fn sec_a_gif_header_before_an_html_page_is_no_cover() {
    let mut fake = b"GIF89a".to_vec();
    fake.extend([0x01, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00]);
    fake.extend(b"<html><body><script>document.title='ZOOSCRIPT'</script></body></html>");
    assert_eq!(crate::meta::checked_image_extension(&fake), None);
    let data = book_with_cover(fake);
    let meta = Mobi::parse(&data).unwrap().metadata().unwrap();
    assert_eq!(meta.cover, None);
    // A real GIF is an image.
    assert_eq!(
        crate::meta::checked_image_extension(&gif(4, 4)),
        Some("gif")
    );
    let data = book_with_cover(gif(4, 4));
    let meta = Mobi::parse(&data).unwrap().metadata().unwrap();
    assert_eq!(meta.cover.map(|c| c.extension), Some("gif".to_owned()));
}

#[test]
fn sec_200000_authors_give_a_bounded_list_in_linear_time() {
    let mut value = String::new();
    for n in 100_000..300_000 {
        value.push_str(&format!("a{n}&"));
    }
    let authors = ryn_test_rules::cpu::within(
        std::time::Duration::from_secs(5),
        "the split of 200,000 authors",
        move || split_unique(std::iter::once(value), &['&', ';']),
    );
    assert_eq!(authors.len(), MAX_METADATA_LIST);
    assert_eq!(authors[0], "a100000");
}
