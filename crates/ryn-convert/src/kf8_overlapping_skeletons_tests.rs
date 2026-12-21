use super::*;
use crate::indx::tests::{TestEntry, index_records};
use crate::mobi::tests::record0;
use crate::pdb::{Pdb, tests::pdb};

const SKELETON_INDEX: u32 = 2;

/// Builds a KF8 book: record 0, one uncompressed text record, and the skeleton index.
/// The book has no fragment index and no FDST record, so flow 0 is the whole text.
fn book_with_skeletons(text: &[u8], skeletons: &[TestEntry<'_>]) -> Vec<u8> {
    let fields: Vec<(usize, u32)> = vec![(0x24, 8), (0xFC, SKELETON_INDEX)];
    let mut records = vec![Vec::new(), text.to_vec()];
    records.extend(index_records(&[(1, 1, 0x01), (6, 2, 0x02)], skeletons, &[]));
    records[0] = record0(1, text.len(), 1, &fields, &[]);
    pdb("S04", b"BOOKMOBI", &records)
}

#[test]
fn sec_overlapping_kf8_skeletons_stay_within_flow_0() {
    let text = vec![b'a'; 4096];
    let skeletons: Vec<TestEntry<'_>> = (0..3000)
        .map(|_| ("S", vec![(1, vec![0]), (6, vec![0, text.len() as u64])]))
        .collect();
    let data = book_with_skeletons(&text, &skeletons);
    let pdb = Pdb::parse(&data).unwrap();
    let section = Section::new(&pdb, 0, pdb.record_count()).unwrap();
    // Every entry of the index must read as a skeleton, or the test proves nothing.
    let mobi = section.header.mobi.as_ref().unwrap();
    assert_eq!(
        Index::read(&section, mobi.skeleton_index)
            .unwrap()
            .entries
            .len(),
        3000
    );
    match assemble(&section) {
        Err(_) => {}
        Ok(assembled) => {
            let total: usize = assembled.parts.iter().map(|p| p.html.len()).sum();
            assert!(
                total <= text.len(),
                "{} overlapping skeletons made parts of {total} bytes from a flow 0 of {} bytes",
                assembled.parts.len(),
                text.len()
            );
        }
    }
}
