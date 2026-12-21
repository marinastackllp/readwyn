use super::*;

/// Record 0 with a MOBI header of 232 bytes, a full name, and EXTH entries.
pub fn record0(title: &str, exth: &[(u32, &str)], text_length: u32, uid: u32) -> Vec<u8> {
    let mut r = vec![0u8; 16 + 232];
    r[0..2].copy_from_slice(&2u16.to_be_bytes());
    r[4..8].copy_from_slice(&text_length.to_be_bytes());
    r[16..20].copy_from_slice(b"MOBI");
    r[20..24].copy_from_slice(&232u32.to_be_bytes());
    r[28..32].copy_from_slice(&65001u32.to_be_bytes());
    r[32..36].copy_from_slice(&uid.to_be_bytes());
    r[36..40].copy_from_slice(&6u32.to_be_bytes());
    r[128..132].copy_from_slice(&0x40u32.to_be_bytes());
    let mut block = Vec::new();
    for (kind, value) in exth {
        block.extend((*kind).to_be_bytes());
        block.extend((value.len() as u32 + 8).to_be_bytes());
        block.extend(value.as_bytes());
    }
    r.extend(b"EXTH");
    r.extend((block.len() as u32 + 12).to_be_bytes());
    r.extend((exth.len() as u32).to_be_bytes());
    r.extend(block);
    let name_at = r.len() as u32;
    r.extend(title.as_bytes());
    r[84..88].copy_from_slice(&name_at.to_be_bytes());
    r[88..92].copy_from_slice(&(title.len() as u32).to_be_bytes());
    r
}

#[test]
fn record_0_gives_the_title_authors_length_and_asin() {
    let r = record0(
        "அறம்",
        &[(100, "ஜெயமோகன்"), (113, "B00TEST"), (501, "EBOK")],
        1_775_989,
        0x81d4_5588,
    );
    let header = parse_record0(&r, b"Aram_[arrm]\0");
    assert_eq!(header.title.as_deref(), Some("அறம்"));
    assert_eq!(header.authors, ["ஜெயமோகன்"]);
    assert_eq!(header.text_length, 1_775_989);
    assert_eq!(header.unique_id, Some(0x81d4_5588));
    assert_eq!(header.asin.as_deref(), Some("B00TEST"));
    assert_eq!(header.cde_type.as_deref(), Some("EBOK"));
    assert_eq!(header.version, Some(6));
}

#[test]
fn a_field_past_the_declared_header_still_counts_on_a_kindle() {
    let mut r = record0("Title", &[(113, "B00TEST")], 10, 7);
    // A declared header of 8 bytes: the fields stay, and EXTH is not at its place.
    r[20..24].copy_from_slice(&8u32.to_be_bytes());
    let header = parse_record0(&r, b"Name\0");
    assert_eq!(header.unique_id, Some(7));
    assert_eq!(header.version, Some(6));
    assert_eq!(header.title.as_deref(), Some("Title"));
    assert_eq!(header.asin, None);
    r[32..36].copy_from_slice(&u32::MAX.to_be_bytes());
    assert_eq!(parse_record0(&r, b"Name\0").unique_id, Some(u32::MAX));
}

#[test]
fn a_short_record_0_gives_what_it_has() {
    assert_eq!(parse_record0(&[], b"Name\0").title.as_deref(), Some("Name"));
    assert_eq!(parse_record0(&[0; 8], b"\0").text_length, 0);
    let mut r = vec![0u8; 8];
    r[4..8].copy_from_slice(&9u32.to_be_bytes());
    assert_eq!(parse_record0(&r, b"\0").text_length, 9);
    let mut r = vec![0u8; 20];
    r[16..20].copy_from_slice(b"MOBI");
    let header = parse_record0(&r, b"Name\0");
    assert_eq!(header.title.as_deref(), Some("Name"));
    assert_eq!(header.unique_id, None);
}

fn with_raw_exth(entries: &[u8], count: u32) -> Vec<u8> {
    let mut r = record0("Title", &[], 10, 7);
    r.truncate(16 + 232);
    r.extend(b"EXTH");
    r.extend((entries.len() as u32 + 12).to_be_bytes());
    r.extend(count.to_be_bytes());
    r.extend(entries);
    r
}

fn exth_entry(kind: u32, size: u32, data: &[u8]) -> Vec<u8> {
    let mut entry = kind.to_be_bytes().to_vec();
    entry.extend(size.to_be_bytes());
    entry.extend(data);
    entry
}

#[test]
fn an_exth_entry_that_is_too_short_clears_its_value_and_ends_the_list() {
    let mut entries = exth_entry(113, 11, b"B00");
    entries.extend(exth_entry(501, 12, b"EBOK"));
    // Size 4: shorter than the 8 bytes of its own head.
    entries.extend(exth_entry(113, 4, b""));
    entries.extend(exth_entry(100, 9, b"X"));
    let header = parse_record0(&with_raw_exth(&entries, 4), b"\0");
    assert_eq!(header.asin, None);
    assert_eq!(header.cde_type.as_deref(), Some("EBOK"));
    assert!(header.authors.is_empty());
}

#[test]
fn an_exth_entry_that_does_not_fit_ends_the_list() {
    let mut entries = exth_entry(100, 9, b"A");
    entries.extend(exth_entry(100, 900, b"B"));
    entries.extend(exth_entry(113, 9, b"C"));
    let header = parse_record0(&with_raw_exth(&entries, 3), b"\0");
    assert_eq!(header.authors, ["A"]);
    assert_eq!(header.asin, None);
    let header = parse_record0(&with_raw_exth(&exth_entry(100, 9, b"A"), 0), b"\0");
    assert!(header.authors.is_empty());
}

fn file_with(record0: &[u8], kind: &[u8; 8], count: u16) -> tempfile::NamedTempFile {
    let mut bytes = vec![0u8; 78];
    bytes[..4].copy_from_slice(b"Name");
    bytes[60..68].copy_from_slice(kind);
    bytes[76..78].copy_from_slice(&count.to_be_bytes());
    let start = 78 + 16 + 2;
    bytes.extend((start as u32).to_be_bytes());
    bytes.extend([0; 4]);
    bytes.extend(((start + record0.len()) as u32).to_be_bytes());
    bytes.extend([0; 4]);
    bytes.extend([0, 0]);
    bytes.extend(record0);
    bytes.extend(b"next");
    let file = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(file.path(), bytes).unwrap();
    file
}

#[test]
fn a_file_gives_a_header_only_with_a_sound_first_record() {
    let plain = vec![0u8; 16];
    let read = |file: tempfile::NamedTempFile| read_header(file.path());
    assert!(read(file_with(&plain, b"BOOKMOBI", 2)).is_some());
    assert!(read(file_with(&plain, b"TEXtREAd", 2)).is_some());
    assert_eq!(read(file_with(&plain, b"OTHERXXX", 2)), None);
    assert_eq!(read(file_with(&plain, b"BOOKMOBI", 0)), None);
    assert_eq!(read(file_with(&[], b"BOOKMOBI", 2)), None);
    assert_eq!(
        read(file_with(&vec![0; (1 << 20) + 1], b"BOOKMOBI", 2)),
        None
    );
    assert!(read(file_with(&vec![0; 1 << 20], b"BOOKMOBI", 2)).is_some());
}

#[test]
fn a_palmdoc_book_has_its_database_name() {
    let mut r = vec![0u8; 16];
    r[4..8].copy_from_slice(&500u32.to_be_bytes());
    let header = parse_record0(&r, b"Plain_Text\0\0");
    assert_eq!(header.title.as_deref(), Some("Plain_Text"));
    assert_eq!(header.text_length, 500);
    assert_eq!(header.unique_id, None);
}

/// `record0` with the encoding field 1200 and each text value in UTF-16LE.
fn utf16_record0(title: &str, exth: &[(u32, &str)]) -> Vec<u8> {
    let wide = |text: &str| -> Vec<u8> { text.encode_utf16().flat_map(u16::to_le_bytes).collect() };
    let mut r = vec![0u8; 16 + 232];
    r[0..2].copy_from_slice(&2u16.to_be_bytes());
    r[16..20].copy_from_slice(b"MOBI");
    r[20..24].copy_from_slice(&232u32.to_be_bytes());
    r[28..32].copy_from_slice(&1200u32.to_be_bytes());
    r[36..40].copy_from_slice(&6u32.to_be_bytes());
    r[128..132].copy_from_slice(&0x40u32.to_be_bytes());
    let mut block = Vec::new();
    for (kind, value) in exth {
        let value = wide(value);
        block.extend((*kind).to_be_bytes());
        block.extend((value.len() as u32 + 8).to_be_bytes());
        block.extend(value);
    }
    r.extend(b"EXTH");
    r.extend((block.len() as u32 + 12).to_be_bytes());
    r.extend((exth.len() as u32).to_be_bytes());
    r.extend(block);
    let title = wide(title);
    let name_at = r.len() as u32;
    r.extend(&title);
    r[84..88].copy_from_slice(&name_at.to_be_bytes());
    r[88..92].copy_from_slice(&(title.len() as u32).to_be_bytes());
    r
}

#[test]
fn a_utf16_header_decodes_like_the_import() {
    let r = utf16_record0(
        "Zoo Book",
        &[(100, "Zoo Author"), (113, "B00ZOO0000"), (501, "EBOK")],
    );
    let header = parse_record0(&r, b"Zoo_Book\0");
    assert_eq!(header.title.as_deref(), Some("Zoo Book"));
    assert_eq!(header.authors, ["Zoo Author"]);
    assert_eq!(header.asin.as_deref(), Some("B00ZOO0000"));
    assert_eq!(header.cde_type.as_deref(), Some("EBOK"));
}
