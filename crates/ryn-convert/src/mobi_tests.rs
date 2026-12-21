use super::*;
use crate::pdb::tests::pdb;

/// Builds record 0 with a MOBI header of `length` bytes and these EXTH entries.
pub fn record0(
    compression: u16,
    text_length: usize,
    text_records: u16,
    fields: &[(usize, u32)],
    exth: &[(u32, &[u8])],
) -> Vec<u8> {
    let length = 0x108 - 16;
    let mut r = vec![0u8; 16 + length];
    r[0..2].copy_from_slice(&compression.to_be_bytes());
    r[4..8].copy_from_slice(&(text_length as u32).to_be_bytes());
    r[8..10].copy_from_slice(&text_records.to_be_bytes());
    r[10..12].copy_from_slice(&4096u16.to_be_bytes());
    r[16..20].copy_from_slice(b"MOBI");
    r[20..24].copy_from_slice(&(length as u32).to_be_bytes());
    for at in [
        0x28usize, 0x2C, 0x30, 0x34, 0x38, 0x3C, 0x40, 0x44, 0x48, 0x4C, 0x6C, 0x70, 0xA8, 0xC0,
        0xC4, 0xF4, 0xF8, 0xFC, 0x100, 0x104,
    ] {
        r[at..at + 4].copy_from_slice(&NO_INDEX.to_be_bytes());
    }
    r[0xAC..0xB0].copy_from_slice(&0u32.to_be_bytes());
    r[0x1C..0x20].copy_from_slice(&ENCODING_UTF8.to_be_bytes());
    r[0x24..0x28].copy_from_slice(&6u32.to_be_bytes());
    for &(at, value) in fields {
        r[at..at + 4].copy_from_slice(&value.to_be_bytes());
    }
    if !exth.is_empty() {
        r[0x80..0x84].copy_from_slice(&0x40u32.to_be_bytes());
        let mut block = Vec::new();
        for (kind, data) in exth {
            block.extend_from_slice(&kind.to_be_bytes());
            block.extend_from_slice(&((data.len() + 8) as u32).to_be_bytes());
            block.extend_from_slice(data);
        }
        r.extend_from_slice(b"EXTH");
        r.extend_from_slice(&((block.len() + 12) as u32).to_be_bytes());
        r.extend_from_slice(&(exth.len() as u32).to_be_bytes());
        r.extend_from_slice(&block);
    }
    r
}

#[test]
fn a_field_past_the_declared_header_or_with_all_bits_set_is_no_field() {
    let mut r = vec![0u8; 16 + 232];
    r[16..20].copy_from_slice(b"MOBI");
    r[20..24].copy_from_slice(&232u32.to_be_bytes());
    r[0x20..0x24].copy_from_slice(&7u32.to_be_bytes());
    // EXTH flags with all bits set: no EXTH block, in the rule of the converter.
    r[0x80..0x84].copy_from_slice(&u32::MAX.to_be_bytes());
    r.extend(b"EXTH");
    r.extend(21u32.to_be_bytes());
    r.extend(1u32.to_be_bytes());
    r.extend(100u32.to_be_bytes());
    r.extend(9u32.to_be_bytes());
    r.push(b'A');
    let header = Header::parse(&r).unwrap();
    assert!(header.exth.is_empty());
    assert_eq!(header.mobi.as_ref().unwrap().exth_flags, 0);
    assert_eq!(header.mobi.as_ref().unwrap().unique_id, 7);
    // A header of 8 bytes declares no field after the version.
    r[20..24].copy_from_slice(&8u32.to_be_bytes());
    let header = Header::parse(&r).unwrap();
    assert_eq!(header.mobi.as_ref().unwrap().unique_id, NO_INDEX);
    // A header longer than the record holds what the record holds.
    r[20..24].copy_from_slice(&u32::MAX.to_be_bytes());
    let header = Header::parse(&r).unwrap();
    assert_eq!(header.mobi.as_ref().unwrap().header_length, r.len() - 16);
}

#[test]
fn a_short_record_0_or_mobi_header_is_refused_with_its_reason() {
    let reason =
        |record0: &[u8]| ConvertError::from(Header::parse(record0).unwrap_err()).to_string();
    assert!(reason(&[0; 15]).contains("record 0 is shorter than a PalmDOC header"));
    let mut r = vec![0u8; 20];
    r[16..20].copy_from_slice(b"MOBI");
    assert!(reason(&r).contains("the MOBI header is truncated"));
}

#[test]
fn reads_the_mobi_header_and_exth() {
    let r0 = record0(
        1,
        5,
        1,
        &[(0x24, 8), (0x6C, 3), (0xC0, 7), (0xF4, 9)],
        &[(100, b"An Author"), (201, &0u32.to_be_bytes())],
    );
    let header = Header::parse(&r0).unwrap();
    let mobi = header.mobi.as_ref().unwrap();
    assert_eq!(header.version(), 8);
    assert_eq!(mobi.first_image, 3);
    assert_eq!(mobi.fdst, 7);
    assert_eq!(mobi.ncx_index, 9);
    assert_eq!(mobi.skeleton_index, NO_INDEX);
    assert!(header.is_utf8());
    assert_eq!(header.exth_values(100).next(), Some(&b"An Author"[..]));
    assert_eq!(header.exth_u32(201), Some(0));
}

#[test]
fn a_short_old_header_leaves_the_later_fields_unset() {
    let mut r0 = record0(1, 5, 1, &[(0x24, 3)], &[]);
    // A version 3 header of 0x74 bytes: it ends after the HUFF record field.
    r0[20..24].copy_from_slice(&0x74u32.to_be_bytes());
    let header = Header::parse(&r0).unwrap();
    let mobi = header.mobi.unwrap();
    assert_eq!(mobi.version, 3);
    assert_eq!(mobi.ncx_index, NO_INDEX);
    assert_eq!(mobi.extra_flags, 0);
    assert_eq!(mobi.exth_flags, 0);
}

#[test]
fn reads_uncompressed_and_palmdoc_text() {
    let r0 = record0(1, 11, 2, &[], &[]);
    let data = pdb(
        "T",
        b"BOOKMOBI",
        &[r0, b"hello ".to_vec(), b"world".to_vec()],
    );
    let parsed = Pdb::parse(&data).unwrap();
    let section = Section::new(&parsed, 0, parsed.record_count()).unwrap();
    assert_eq!(section.text().unwrap(), b"hello world");

    // PalmDOC: 'a', 'b', then a back-reference of distance 2 and length 3.
    let r0 = record0(2, 5, 1, &[], &[]);
    let data = pdb("T", b"BOOKMOBI", &[r0, vec![b'a', b'b', 0x80, 0x10]]);
    let pdb = Pdb::parse(&data).unwrap();
    let section = Section::new(&pdb, 0, pdb.record_count()).unwrap();
    assert_eq!(section.text().unwrap(), b"ababa");
}

#[test]
fn encrypted_text_is_drm() {
    let mut r0 = record0(1, 5, 1, &[], &[]);
    r0[12..14].copy_from_slice(&2u16.to_be_bytes());
    let data = pdb("T", b"BOOKMOBI", &[r0, b"hello".to_vec()]);
    let pdb = Pdb::parse(&data).unwrap();
    let section = Section::new(&pdb, 0, pdb.record_count()).unwrap();
    assert!(matches!(section.text(), Err(ConvertError::Drm)));
}

#[test]
fn a_book_without_its_first_text_record_is_corrupt() {
    let r0 = record0(1, 5, 3, &[], &[]);
    let data = pdb("T", b"BOOKMOBI", &[r0]);
    let pdb = Pdb::parse(&data).unwrap();
    let section = Section::new(&pdb, 0, pdb.record_count()).unwrap();
    assert!(matches!(section.text(), Err(ConvertError::Corrupt(_))));
}

/// A text count past the records: the header names 5 text
/// records, and the file has one and the end-of-file record. The text that the file
/// holds stays.
#[test]
fn sec_a_count_of_text_records_past_the_records_keeps_the_text() {
    let r0 = record0(1, 0, 5, &[], &[]);
    let eof = ryn_formats::palm::END_OF_FILE.to_vec();
    let data = pdb("T", b"BOOKMOBI", &[r0.clone(), b"hello".to_vec(), eof]);
    let parsed = Pdb::parse(&data).unwrap();
    let section = Section::new(&parsed, 0, parsed.record_count()).unwrap();
    assert_eq!(section.text().unwrap(), b"hello");
    // Without the end-of-file record, the last record ends the text.
    let data = pdb("T", b"BOOKMOBI", &[r0, b"hello".to_vec()]);
    let parsed = Pdb::parse(&data).unwrap();
    let section = Section::new(&parsed, 0, parsed.record_count()).unwrap();
    assert_eq!(section.text().unwrap(), b"hello");
}

/// A flood of PalmDOC back references: one PalmDOC record of back
/// references asks for far more text than a record holds. The conversion refuses it
/// before it holds the text.
#[test]
fn sec_a_palmdoc_record_of_back_references_is_corrupt() {
    let mut record = b"aaaaaaaaaa".to_vec();
    for _ in 0..200_000 {
        record.extend([0x80, 0x0F]);
    }
    let r0 = record0(2, 2_000_010, 1, &[], &[]);
    let data = pdb("T", b"BOOKMOBI", &[r0, record]);
    let parsed = Pdb::parse(&data).unwrap();
    let section = Section::new(&parsed, 0, parsed.record_count()).unwrap();
    assert!(matches!(section.text(), Err(ConvertError::Corrupt(_))));
}
