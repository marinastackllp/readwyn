//! The titles of the guide of a KF8 book: many entries can name one CNCX string of 1 MiB.

use super::*;
use crate::indx::tests::{TestEntry, cncx_record, index_records};
use crate::mobi::tests::record0;
use crate::mobi6::MAX_TOC_LABELS;
use crate::pdb::{Pdb, tests::pdb};

/// A KF8 book with one skeleton, one fragment at its body, and a guide index with these
/// entries: tag 1 is the title in `cncx`, tag 6 the fragment and the offset.
fn book(entries: &[TestEntry<'_>], cncx: &[&[u8]]) -> Vec<u8> {
    let skeleton = b"<html><body></body></html>";
    let fragment = b"<p>Zoo text.</p>";
    let text = [&skeleton[..], &fragment[..]].concat();
    let mut records = vec![Vec::new(), text.clone()];
    let skeletons = records.len() as u32;
    records.extend(index_records(
        &[(1, 1, 0x01), (6, 2, 0x02)],
        &[("S", vec![(1, vec![1]), (6, vec![0, skeleton.len() as u64])])],
        &[],
    ));
    let fragments = records.len() as u32;
    records.extend(index_records(
        &[(6, 2, 0x01)],
        &[("12", vec![(6, vec![0, fragment.len() as u64])])],
        &[],
    ));
    let guide = records.len() as u32;
    records.extend(index_records(&[(1, 1, 0x01), (6, 2, 0x02)], entries, cncx));
    let fields = [
        (0x24, 8),
        (0xFC, skeletons),
        (0xF8, fragments),
        (0x104, guide),
    ];
    records[0] = record0(1, text.len(), 1, &fields, &[]);
    pdb("KF8", b"BOOKMOBI", &records)
}

fn convert_book(data: &[u8]) -> Book {
    let pdb = Pdb::parse(data).expect("a Palm database");
    let section = Section::new(&pdb, 0, pdb.record_count()).expect("a book");
    convert(&section, data).expect("a converted book")
}

#[test]
fn sec_guide_entries_that_name_one_long_title_do_not_copy_it_each() {
    let long = "L".repeat(1 << 20);
    let (cncx, offsets) = cncx_record(&[&long]);
    let entries: Vec<TestEntry<'_>> = (0..50)
        .map(|_| ("toc", vec![(1, vec![offsets[0]]), (6, vec![0, 0])]))
        .collect();
    let book = convert_book(&book(&entries, &[&cncx]));
    assert!(!book.guide.is_empty(), "the guide lost its entries");
    let titles: usize = book.guide.iter().map(|g| g.title.len()).sum();
    assert!(
        titles <= MAX_TOC_LABELS,
        "the guide holds {titles} bytes of titles"
    );
}

#[test]
fn sec_a_guide_of_many_entries_stays_short() {
    let (cncx, offsets) = cncx_record(&["Contents"]);
    let entries: Vec<TestEntry<'_>> = (0..5_000)
        .map(|_| ("toc", vec![(1, vec![offsets[0]]), (6, vec![0, 0])]))
        .collect();
    let book = convert_book(&book(&entries, &[&cncx]));
    assert!(
        (1..=1_000).contains(&book.guide.len()),
        "the guide holds {} entries",
        book.guide.len()
    );
    assert_eq!(book.guide[0].kind, "toc");
    assert_eq!(book.guide[0].title, "Contents");
}
