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
    let index = Index::read_limited(&section, 1, 3, MAX_INDEX_VALUES).expect("an index");
    let offsets: Vec<Option<u64>> = index.entries.iter().map(|e| e.tag(1)).collect();
    assert_eq!(offsets, vec![Some(0), Some(1), Some(2)]);
    let all = Index::read(&section, 1).expect("an index");
    assert_eq!(all.entries.len(), 5, "a real index stays whole");
    const { assert!(MAX_INDEX_ENTRIES >= 1_000_000) };
}

#[test]
fn sec_an_entry_keeps_no_tag_without_a_value() {
    let tags: Vec<(u8, u8, u8)> = (1..=40).map(|tag| (tag, 1, 0x01)).collect();
    let entries = vec![("", vec![(1u8, Vec::new())]); 32_000];
    let mut records = vec![record0(1, 0, 0, &[], &[])];
    records.extend(index_records(&tags, &entries, &[]));
    let data = pdb("I", b"BOOKMOBI", &records);
    let pdb = Pdb::parse(&data).expect("a Palm database");
    let section = Section::new(&pdb, 0, pdb.record_count()).expect("a book");
    let index = Index::read(&section, 1).expect("an index");
    assert_eq!(index.entries.len(), 32_000);
    let kept: usize = index.entries.iter().map(|e| e.tags.len()).sum();
    assert_eq!(kept, 0, "{} bytes of the file hold no value", data.len());
}

#[test]
fn sec_the_reader_of_an_index_stops_at_its_count_of_values() {
    let entries: Vec<_> = (0..5u64)
        .map(|k| ("", vec![(1u8, vec![k]), (2, vec![k])]))
        .collect();
    let mut records = vec![record0(1, 0, 0, &[], &[])];
    records.extend(index_records(&[(1, 1, 0x01), (2, 1, 0x02)], &entries, &[]));
    let data = pdb("I", b"BOOKMOBI", &records);
    let pdb = Pdb::parse(&data).expect("a Palm database");
    let section = Section::new(&pdb, 0, pdb.record_count()).expect("a book");
    let index = Index::read_limited(&section, 1, MAX_INDEX_ENTRIES, 5).expect("an index");
    let offsets: Vec<Option<u64>> = index.entries.iter().map(|e| e.tag(1)).collect();
    assert_eq!(offsets, vec![Some(0), Some(1)]);
}

#[test]
fn sec_a_table_with_thousands_of_tags_is_refused() {
    let tags = vec![(1u8, 1u8, 0x01u8); 5_000];
    let mut records = vec![record0(1, 0, 0, &[], &[])];
    records.extend(index_records(&tags, &[("", vec![(1u8, vec![7])])], &[]));
    let data = pdb("I", b"BOOKMOBI", &records);
    let pdb = Pdb::parse(&data).expect("a Palm database");
    let section = Section::new(&pdb, 0, pdb.record_count()).expect("a book");
    let refused = Index::read(&section, 1);
    assert!(
        matches!(refused, Err(ConvertError::Corrupt(_))),
        "{refused:?}"
    );
}
