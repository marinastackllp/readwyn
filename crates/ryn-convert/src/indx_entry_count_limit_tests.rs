use super::tests::index_records;
use super::*;
use crate::mobi::tests::record0;
use crate::pdb::{Pdb, tests::pdb};

#[test]
fn sec_the_reader_of_an_index_stops_at_its_count_of_entries() {
    let entries: Vec<_> = (0..5u64).map(|k| ("", vec![(1u8, vec![k])])).collect();
    let mut records = vec![record0(1, 0, 0, &[], &[])];
    records.extend(index_records(&[(1, 1, 0x01)], &entries, &[]));
    let data = pdb("I", b"BOOKMOBI", &records);
    let pdb = Pdb::parse(&data).expect("a Palm database");
    let section = Section::new(&pdb, 0, pdb.record_count()).expect("a book");
    let index = Index::read_limited(&section, 1, 3).expect("an index");
    let offsets: Vec<Option<u64>> = index.entries.iter().map(|e| e.tag(1)).collect();
    assert_eq!(offsets, vec![Some(0), Some(1), Some(2)]);
    let all = Index::read(&section, 1).expect("an index");
    assert_eq!(all.entries.len(), 5, "a real index stays whole");
    const { assert!(MAX_INDEX_ENTRIES >= 1_000_000) };
}
