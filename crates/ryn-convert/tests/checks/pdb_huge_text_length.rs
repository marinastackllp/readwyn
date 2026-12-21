/// Builds a Palm database of type `kind` (type and creator, 8 bytes) with these records.
fn palm_database(kind: &[u8; 8], records: &[Vec<u8>]) -> Vec<u8> {
    let mut out = vec![0u8; 78];
    out[..4].copy_from_slice(b"Fuzz");
    out[60..68].copy_from_slice(kind);
    out[76..78].copy_from_slice(&(records.len() as u16).to_be_bytes());
    let mut offset = 78 + records.len() * 8 + 2;
    for (index, record) in records.iter().enumerate() {
        out.extend_from_slice(&(offset as u32).to_be_bytes());
        out.extend_from_slice(&((index as u32) * 2).to_be_bytes());
        offset += record.len();
    }
    out.extend_from_slice(&[0, 0]);
    for record in records {
        out.extend_from_slice(record);
    }
    out
}

/// A PalmDOC header (record 0 without a MOBI header): no compression, this text length,
/// and this count of text records.
fn palmdoc_record0(text_length: u32, text_records: u16) -> Vec<u8> {
    let mut r = vec![0u8; 16];
    r[0..2].copy_from_slice(&1u16.to_be_bytes());
    r[4..8].copy_from_slice(&text_length.to_be_bytes());
    r[8..10].copy_from_slice(&text_records.to_be_bytes());
    r[10..12].copy_from_slice(&4096u16.to_be_bytes());
    r
}

/// The text length of the PalmDOC header is a field of the file. A file of a few hundred
/// bytes must not make the reader reserve memory for 4 GiB of text: the reserved capacity
/// must follow the records that the file holds.
#[test]
fn fuzz_a_huge_text_length_does_not_reserve_memory_for_it() {
    let file = palm_database(
        b"TEXtREAd",
        &[palmdoc_record0(u32::MAX, 1), b"Hello, world.".to_vec()],
    );
    assert!(file.len() < 200);
    let text = ryn_convert::mobi_text(&file).expect("a small PalmDOC book");
    assert_eq!(text.text, b"Hello, world.");
    assert!(
        text.text.capacity() < 1 << 20,
        "a file of {} bytes reserved {} bytes for its text",
        file.len(),
        text.text.capacity()
    );
}
