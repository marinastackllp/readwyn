use std::path::PathBuf;

use ryn_kindle::header::{parse_record0, read_header};

/// The limit of the length of record 0 that `read_header` reads.
const MIB: usize = 1 << 20;

fn be32(value: u32) -> [u8; 4] {
    value.to_be_bytes()
}

/// One EXTH entry: its type, its size (8 + the value), and its value.
fn entry(kind: u32, value: &[u8]) -> Vec<u8> {
    let mut out = be32(kind).to_vec();
    out.extend(be32(value.len() as u32 + 8));
    out.extend(value);
    out
}

/// Record 0 with a UTF-8 MOBI header of 232 bytes, the EXTH flags `flags`, an EXTH block
/// with the raw entries `entries` (of `count` entries), and the full name `full_name`.
fn mobi_record0(full_name: &str, entries: &[u8], count: u32, flags: u32) -> Vec<u8> {
    let mut r = vec![0u8; 16 + 232];
    r[0..2].copy_from_slice(&1u16.to_be_bytes());
    r[4..8].copy_from_slice(&be32(4321));
    r[16..20].copy_from_slice(b"MOBI");
    r[20..24].copy_from_slice(&be32(232));
    r[28..32].copy_from_slice(&be32(65001));
    r[32..36].copy_from_slice(&be32(0x0000_ABCD));
    r[36..40].copy_from_slice(&be32(6));
    r[128..132].copy_from_slice(&be32(flags));
    r.extend(b"EXTH");
    r.extend(be32(entries.len() as u32 + 12));
    r.extend(be32(count));
    r.extend(entries);
    let name_at = r.len() as u32;
    r.extend(full_name.as_bytes());
    r[84..88].copy_from_slice(&be32(name_at));
    r[88..92].copy_from_slice(&be32(full_name.len() as u32));
    r
}

fn dune_record0() -> Vec<u8> {
    mobi_record0("Dune", &entry(100, b"Frank Herbert"), 1, 0x40)
}

/// The 78 bytes of a Palm database header: the name, the type, and the record count.
fn palm_header(kind: &[u8; 8], name: &str, count: u16) -> Vec<u8> {
    let mut out = vec![0u8; 78];
    out[..name.len()].copy_from_slice(name.as_bytes());
    out[60..68].copy_from_slice(kind);
    out[76..78].copy_from_slice(&count.to_be_bytes());
    out
}

/// A Palm database with these records, each at the offset of its entry in the list.
fn palm_file(kind: &[u8; 8], name: &str, records: &[Vec<u8>]) -> Vec<u8> {
    let mut out = palm_header(kind, name, records.len() as u16);
    let mut at = 78 + 8 * records.len() + 2;
    for (i, record) in records.iter().enumerate() {
        out.extend(be32(at as u32));
        out.extend(be32(i as u32));
        at += record.len();
    }
    out.extend([0, 0]);
    for record in records {
        out.extend(record);
    }
    out
}

fn book_file(bytes: &[u8]) -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::Builder::new()
        .prefix("ryn-kindle-mut-m12-")
        .tempdir()
        .unwrap();
    let path = dir.path().join("book.mobi");
    std::fs::write(&path, bytes).unwrap();
    (dir, path)
}

#[test]
fn mut_a_database_without_records_is_no_book() {
    // The count is 0, but a record list and a record 0 follow the header.
    let mut bytes = palm_header(b"BOOKMOBI", "Dune", 0);
    bytes.extend(be32(86));
    bytes.extend(be32(0));
    bytes.extend(dune_record0());
    let (_dir, path) = book_file(&bytes);
    assert_eq!(read_header(&path), None);
}

#[test]
fn mut_a_book_of_one_record_reads_record_0_to_the_end_of_the_file() {
    let mut record0 = vec![0u8; 16];
    record0[4..8].copy_from_slice(&be32(500));
    let (_dir, path) = book_file(&palm_file(b"TEXtREAd", "Plain_Text", &[record0]));
    let header = read_header(&path).expect("a PalmDOC book of one record");
    assert_eq!(header.title.as_deref(), Some("Plain_Text"));
    assert_eq!(header.text_length, 500);
}

#[test]
fn mut_record_0_ends_where_record_1_starts() {
    // Record 1 is longer than the limit of record 0: record 0 must end at its start.
    let text = vec![b'x'; MIB + 16];
    let (_dir, path) = book_file(&palm_file(b"BOOKMOBI", "Dune", &[dune_record0(), text]));
    let header = read_header(&path).expect("a MOBI book");
    assert_eq!(header.title.as_deref(), Some("Dune"));
    assert_eq!(header.authors, ["Frank Herbert"]);
    assert_eq!(header.text_length, 4321);
}

#[test]
fn mut_a_record_list_with_an_empty_record_0_is_no_book() {
    // Record 0 and record 1 start at the same offset: record 0 is empty.
    let mut bytes = palm_header(b"BOOKMOBI", "Dune", 2);
    for id in 0..2 {
        bytes.extend(be32(94));
        bytes.extend(be32(id));
    }
    bytes.extend(dune_record0());
    let (_dir, path) = book_file(&bytes);
    assert_eq!(read_header(&path), None);
}

#[test]
fn mut_a_record_0_over_one_mebibyte_is_no_book() {
    let mut record0 = dune_record0();
    record0.resize(MIB + 1, 0);
    let (_dir, path) = book_file(&palm_file(
        b"BOOKMOBI",
        "Dune",
        &[record0, b"<html></html>".to_vec()],
    ));
    assert_eq!(read_header(&path), None);
}

#[test]
fn mut_a_record_0_of_exactly_one_mebibyte_is_read() {
    let mut record0 = dune_record0();
    record0.resize(MIB, 0);
    let (_dir, path) = book_file(&palm_file(
        b"BOOKMOBI",
        "Dune",
        &[record0, b"<html></html>".to_vec()],
    ));
    let header = read_header(&path).expect("a record 0 at the limit");
    assert_eq!(header.title.as_deref(), Some("Dune"));
    assert_eq!(header.authors, ["Frank Herbert"]);
}

#[test]
fn mut_a_mobi_header_without_a_full_name_takes_the_database_name() {
    let record0 = mobi_record0("", &entry(100, b"Frank Herbert"), 1, 0x40);
    let header = parse_record0(&record0, b"Dune_Messiah\0\0\0\0");
    assert_eq!(header.title.as_deref(), Some("Dune_Messiah"));
    assert_eq!(header.authors, ["Frank Herbert"]);
}

#[test]
fn mut_an_exth_block_without_its_flag_is_not_read() {
    let mut entries = entry(100, b"Frank Herbert");
    entries.extend(entry(113, b"B00TEST"));
    let record0 = mobi_record0("Dune", &entries, 2, 0);
    let header = parse_record0(&record0, b"Dune\0");
    assert_eq!(header.title.as_deref(), Some("Dune"));
    assert!(header.authors.is_empty(), "{:?}", header.authors);
    assert_eq!(header.asin, None);
}

#[test]
fn mut_an_exth_entry_of_eight_bytes_does_not_end_the_list() {
    // An entry with an empty value is 8 bytes long; the entry after it still counts.
    let mut entries = entry(501, b"");
    entries.extend(entry(100, b"Frank Herbert"));
    let record0 = mobi_record0("Dune", &entries, 2, 0x40);
    let header = parse_record0(&record0, b"Dune\0");
    assert_eq!(header.cde_type, None);
    assert_eq!(header.authors, ["Frank Herbert"]);
}

#[test]
fn mut_an_exth_entry_shorter_than_its_header_ends_the_list() {
    // The first entry claims 4 bytes, less than its own 8 bytes of type and size. If the
    // walk went on 4 bytes, it would read an entry of type 4 and size 16 there, and then
    // the author entry after it.
    let mut entries = be32(999).to_vec();
    entries.extend(be32(4));
    entries.extend(be32(16));
    entries.extend([0u8; 8]);
    entries.extend(entry(100, b"Frank Herbert"));
    let record0 = mobi_record0("Dune", &entries, 3, 0x40);
    let header = parse_record0(&record0, b"Dune\0");
    assert_eq!(header.title.as_deref(), Some("Dune"));
    assert!(header.authors.is_empty(), "{:?}", header.authors);
}
