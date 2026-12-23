mod common;

use common::{full_spec, long_spec, tamil_spec, write_temp};
use ryn_api::Format;
use ryn_fixtures::books::{BookSpec, MobiCompression, mobi};
use ryn_formats::{FormatError, extract_text, read_metadata, word_count};

const COMPRESSIONS: [MobiCompression; 3] = [
    MobiCompression::None,
    MobiCompression::PalmDoc,
    MobiCompression::Huff,
];

fn record0_offset(bytes: &[u8]) -> usize {
    u32::from_be_bytes(bytes[78..82].try_into().unwrap()) as usize
}

fn patch_exth_type(bytes: &mut [u8], from: u32, to: u32) {
    let start = record0_offset(bytes);
    let exth = start
        + bytes[start..]
            .windows(4)
            .position(|w| w == b"EXTH")
            .expect("an EXTH header");
    let mut at = exth + 12;
    loop {
        let kind = u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap());
        let len = u32::from_be_bytes(bytes[at + 4..at + 8].try_into().unwrap()) as usize;
        if kind == from {
            bytes[at..at + 4].copy_from_slice(&to.to_be_bytes());
            return;
        }
        at += len;
    }
}

fn joined_paragraphs(spec: &BookSpec) -> String {
    let paragraphs: Vec<&str> = spec.chapters.iter().flatten().map(String::as_str).collect();
    paragraphs.join("\n")
}

#[test]
fn reads_mobi_metadata() {
    let spec = full_spec();
    for compression in COMPRESSIONS {
        let (_dir, path) = write_temp("book.mobi", &mobi(&spec, compression));
        let meta = read_metadata(&path, Format::Mobi).unwrap();
        assert_eq!(meta.title.as_deref(), Some("The Left Hand of Darkness"));
        assert_eq!(meta.authors, vec!["Ursula K. Le Guin", "Second Author"]);
        assert_eq!(meta.languages, vec!["en"]);
        assert_eq!(
            meta.identifiers.get("isbn").map(String::as_str),
            Some("9780306406157")
        );
        assert_eq!(
            meta.description.as_deref(),
            Some("A story about Gethen & its people.")
        );
        assert_eq!(meta.publisher.as_deref(), Some("Ace Books"));
        assert_eq!(meta.pubdate.as_deref(), Some("1969-03-01"));
        assert_eq!(meta.subjects, vec!["Science Fiction", "Classics"]);
        assert_eq!(meta.series, None);
        let cover = meta.cover.expect("a cover");
        assert_eq!(Some(cover.bytes), spec.cover);
        assert_eq!(cover.extension, "jpg");
    }
}

#[test]
fn extracts_mobi_text() {
    let spec = full_spec();
    for compression in COMPRESSIONS {
        let (_dir, path) = write_temp("book.mobi", &mobi(&spec, compression));
        assert_eq!(
            extract_text(&path, Format::Mobi).unwrap(),
            joined_paragraphs(&spec)
        );
    }
}

#[test]
fn keeps_tamil_unicode_in_mobi() {
    let spec = tamil_spec();
    for compression in COMPRESSIONS {
        let (_dir, path) = write_temp("book.mobi", &mobi(&spec, compression));
        let meta = read_metadata(&path, Format::Mobi).unwrap();
        assert_eq!(meta.title.as_deref(), Some("அறம்"));
        assert_eq!(meta.authors, vec!["ஜெயமோகன்"]);
        assert_eq!(meta.languages, vec!["ta"]);
        assert_eq!(
            extract_text(&path, Format::Mobi).unwrap(),
            joined_paragraphs(&spec)
        );
        assert_eq!(word_count(&path, Format::Mobi).unwrap(), spec.word_count());
    }
}

#[test]
fn mobi_word_count_matches_the_spec_across_records() {
    let spec = long_spec();
    for compression in COMPRESSIONS {
        let bytes = mobi(&spec, compression);
        let start = record0_offset(&bytes);
        let text_records = u16::from_be_bytes([bytes[start + 8], bytes[start + 9]]);
        assert!(text_records > 3, "the text spans several records");
        let (_dir, path) = write_temp("book.mobi", &bytes);
        assert_eq!(word_count(&path, Format::Mobi).unwrap(), spec.word_count());
    }
}

#[test]
fn a_long_tamil_mobi_survives_record_boundaries() {
    let mut spec = tamil_spec();
    spec.chapters = vec![ryn_fixtures::books::paragraphs(200, 15, "அறம்")];
    for compression in COMPRESSIONS {
        let (_dir, path) = write_temp("book.mobi", &mobi(&spec, compression));
        let text = extract_text(&path, Format::Mobi).unwrap();
        assert_eq!(text, joined_paragraphs(&spec));
        assert!(!text.contains('\u{FFFD}'));
    }
}

#[test]
fn title_falls_back_to_the_full_name() {
    let mut bytes = mobi(&full_spec(), MobiCompression::PalmDoc);
    patch_exth_type(&mut bytes, 503, 999);
    let (_dir, path) = write_temp("book.mobi", &bytes);
    let meta = read_metadata(&path, Format::Mobi).unwrap();
    assert_eq!(meta.title.as_deref(), Some("The Left Hand of Darkness"));
}

#[test]
fn cover_falls_back_to_the_thumbnail() {
    let spec = full_spec();
    let mut bytes = mobi(&spec, MobiCompression::None);
    patch_exth_type(&mut bytes, 201, 202);
    let (_dir, path) = write_temp("book.mobi", &bytes);
    let meta = read_metadata(&path, Format::Mobi).unwrap();
    assert_eq!(meta.cover.map(|c| c.bytes), spec.cover);
}

#[test]
fn a_huff_book_with_a_damaged_dictionary_gives_its_metadata_only() {
    let mut bytes = mobi(&full_spec(), MobiCompression::Huff);
    let table = bytes.windows(4).position(|w| w == b"CDIC").unwrap();
    bytes[table] = b'X';
    let (_dir, path) = write_temp("book.mobi", &bytes);
    assert!(matches!(
        extract_text(&path, Format::Mobi),
        Err(FormatError::Malformed(_))
    ));
    let meta = read_metadata(&path, Format::Mobi).unwrap();
    assert_eq!(meta.title.as_deref(), Some("The Left Hand of Darkness"));
}

#[test]
fn a_file_that_is_not_mobi_is_malformed() {
    let (_dir, path) = write_temp("book.mobi", &[0u8; 200]);
    assert!(matches!(
        read_metadata(&path, Format::Mobi),
        Err(FormatError::Malformed(_))
    ));
}

fn palm(kind: &[u8; 8], records: &[&[u8]]) -> Vec<u8> {
    let mut out = vec![0u8; 78];
    out[..4].copy_from_slice(b"Palm");
    out[60..68].copy_from_slice(kind);
    out[76..78].copy_from_slice(&(records.len() as u16).to_be_bytes());
    let mut offset = 78 + records.len() * 8;
    for record in records {
        out.extend((offset as u32).to_be_bytes());
        out.extend([0; 4]);
        offset += record.len();
    }
    for record in records {
        out.extend(*record);
    }
    out
}

fn error_of(bytes: &[u8]) -> String {
    let (_dir, path) = write_temp("book.mobi", bytes);
    read_metadata(&path, Format::Mobi).unwrap_err().to_string()
}

#[test]
fn a_broken_palm_database_is_refused_with_its_reason() {
    assert!(error_of(&[0; 77]).contains("the file is shorter than a PalmDB header"));
    let mut bytes = palm(b"OTHERXXX", &[]);
    assert!(error_of(&bytes).contains("no BOOKMOBI or TEXtREAd type"));
    bytes[60..68].copy_from_slice(b"BOOKMOBI");
    assert!(error_of(&bytes).contains("the PalmDB has no records"));
    bytes[76..78].copy_from_slice(&2u16.to_be_bytes());
    assert!(error_of(&bytes).contains("the record list is truncated"));
    let mut bytes = palm(b"BOOKMOBI", &[&[0; 16], &[0; 16]]);
    bytes[86..90].copy_from_slice(&9999u32.to_be_bytes());
    assert!(error_of(&bytes).contains("a record offset is out of order or past the end"));
    assert!(
        error_of(&palm(b"BOOKMOBI", &[&[0; 15]]))
            .contains("record 0 is shorter than a PalmDOC header")
    );
    let mut record0 = vec![0u8; 20];
    record0[16..20].copy_from_slice(b"MOBI");
    assert!(error_of(&palm(b"BOOKMOBI", &[&record0])).contains("the MOBI header is truncated"));
}

#[test]
fn exth_flags_with_all_bits_set_still_give_the_metadata_of_a_book() {
    let mut record0 = vec![0u8; 16 + 232];
    record0[16..20].copy_from_slice(b"MOBI");
    record0[20..24].copy_from_slice(&232u32.to_be_bytes());
    record0[0x80..0x84].copy_from_slice(&u32::MAX.to_be_bytes());
    record0.extend(b"EXTH");
    record0.extend(25u32.to_be_bytes());
    record0.extend(1u32.to_be_bytes());
    record0.extend(100u32.to_be_bytes());
    record0.extend(13u32.to_be_bytes());
    record0.extend(b"Hello");
    let (_dir, path) = write_temp("book.mobi", &palm(b"BOOKMOBI", &[&record0]));
    let meta = read_metadata(&path, Format::Mobi).unwrap();
    assert_eq!(meta.authors, ["Hello"]);
}

#[test]
fn the_markup_of_a_mobi_keeps_its_tags_and_its_text() {
    let spec = full_spec();
    for compression in COMPRESSIONS {
        let (_dir, path) = write_temp("book.mobi", &mobi(&spec, compression));
        let markup = ryn_formats::mobi_markup(&path).unwrap();
        assert!(markup.contains("<p"), "the markup keeps its tags");
        let text = extract_text(&path, Format::Mobi).unwrap();
        let first = text.split_whitespace().next().unwrap();
        assert!(markup.contains(first), "the markup holds the text");
    }
}

#[test]
fn a_plain_palm_book_with_a_far_reading_position_gives_its_text() {
    let mut record0 = vec![0u8; 16];
    record0[..2].copy_from_slice(&1u16.to_be_bytes());
    record0[4..8].copy_from_slice(&9u32.to_be_bytes());
    record0[8..10].copy_from_slice(&1u16.to_be_bytes());
    record0[12..16].copy_from_slice(&0x0001_2345u32.to_be_bytes());
    let (_dir, path) = write_temp("book.pdb", &palm(b"TEXtREAd", &[&record0, b"Zoo text."]));
    assert_eq!(extract_text(&path, Format::Mobi).unwrap(), "Zoo text.");
}

#[test]
fn the_text_of_a_kf8_book_leaves_out_its_style_sheets_and_drawings() {
    let page = "<html><head></head><body><p>one two three</p></body></html>";
    let sheet = ".a { margin: 0 } .b { color: red }";
    let drawing = "<svg><text>four five</text></svg>";
    let text = [page, sheet, drawing].concat();
    let mut record0 = vec![0u8; 16 + 232];
    record0[..2].copy_from_slice(&1u16.to_be_bytes());
    record0[4..8].copy_from_slice(&(text.len() as u32).to_be_bytes());
    record0[8..10].copy_from_slice(&1u16.to_be_bytes());
    record0[16..20].copy_from_slice(b"MOBI");
    record0[20..24].copy_from_slice(&232u32.to_be_bytes());
    record0[0x1C..0x20].copy_from_slice(&65001u32.to_be_bytes());
    record0[0x24..0x28].copy_from_slice(&8u32.to_be_bytes());
    record0[0xC0..0xC4].copy_from_slice(&2u32.to_be_bytes());
    let mut fdst = b"FDST".to_vec();
    let sheet_at = page.len();
    let drawing_at = sheet_at + sheet.len();
    let ends = [0, sheet_at, sheet_at, drawing_at, drawing_at, text.len()];
    for n in [12, 3].into_iter().chain(ends) {
        fdst.extend((n as u32).to_be_bytes());
    }
    let book = palm(b"BOOKMOBI", &[&record0, text.as_bytes(), &fdst]);
    let (_dir, path) = write_temp("book.azw3", &book);
    assert_eq!(extract_text(&path, Format::Mobi).unwrap(), "one two three");
    assert_eq!(word_count(&path, Format::Mobi).unwrap(), 3);
    assert_eq!(ryn_formats::mobi_markup(&path).unwrap(), page);
}
