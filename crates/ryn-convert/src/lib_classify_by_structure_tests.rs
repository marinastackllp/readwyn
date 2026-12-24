use super::*;
use crate::mobi::NO_INDEX;
use crate::mobi::tests::record0;
use crate::pdb::tests::pdb;

const TEXT: &[u8] = b"<html><head></head><body><p>Zoo text.</p></body></html>";

fn book(version: u32, skeleton_index: u32) -> Vec<u8> {
    let fields = [(0x24, version), (0xFC, skeleton_index)];
    let exth: [(u32, &[u8]); 2] = [(100, b"Zoo Author"), (503, b"Zoo Book")];
    let first = record0(1, TEXT.len(), 1, &fields, &exth);
    pdb("Zoo Book", b"BOOKMOBI", &[first, TEXT.to_vec()])
}

#[test]
fn sec_a_version_of_kf8_without_a_skeleton_index_is_a_mobi_6_book() {
    let data = book(0xFFFF_FFFE, NO_INDEX);
    assert_eq!(classify(&data).unwrap(), SourceKind::Mobi(6));
    let conversion = convert(&data).unwrap();
    assert_eq!(conversion.kind, SourceKind::Mobi(6));
    assert!(!conversion.epub.is_empty());
}

#[test]
fn a_version_of_kf8_with_a_skeleton_index_is_a_kf8_book() {
    assert_eq!(classify(&book(8, 2)).unwrap(), SourceKind::Azw3);
    assert_eq!(classify(&book(6, NO_INDEX)).unwrap(), SourceKind::Mobi(6));
}

#[test]
fn a_text_record_that_starts_with_the_word_boundary_does_not_end_the_book() {
    let texts = [
        "<html><head></head><body><p>Zoo.</p>",
        "BOUNDARY CONDITIONS<p>Yak.</p>",
        "<p>Gnu.</p></body></html>",
    ];
    let whole = texts.concat();
    let mut records = vec![record0(1, whole.len(), 3, &[(0x24, 6)], &[])];
    records.extend(texts.map(|text| text.as_bytes().to_vec()));
    let data = pdb("Zoo Book", b"BOOKMOBI", &records);
    assert_eq!(classify(&data).unwrap(), SourceKind::Mobi(6));
    let conversion = convert(&data).unwrap();
    assert!(conversion.notes.is_empty(), "{:?}", conversion.notes);
    let mut epub = ryn_formats::Epub::from_bytes(conversion.epub).unwrap();
    let shown: String = epub
        .spine_documents()
        .iter()
        .map(|name| epub.read_entry(name).unwrap().unwrap())
        .map(|bytes| ryn_formats::decode_text_file(&bytes))
        .collect();
    for part in ["Zoo.", "BOUNDARY CONDITIONS", "Yak.", "Gnu."] {
        assert!(shown.contains(part), "{part}: {shown}");
    }
    assert_eq!(mobi_text(&data).unwrap().text, whole.as_bytes());
}
