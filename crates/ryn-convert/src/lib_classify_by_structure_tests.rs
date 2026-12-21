//! A MOBI 6 book whose file-version field claims KF8: version 0xFFFFFFFE, no skeleton
//! index, no FDST. `classify` took it for a KF8 book, the KF8 converter found no skeleton
//! index, and the book got no conversion.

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
