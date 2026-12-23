use super::*;
use crate::indx::tests::{TestEntry, cncx_record, index_records};
use crate::mobi::tests::record0;
use crate::mobi6::{MAX_TOC_LABEL, MAX_TOC_LABELS};
use crate::pdb::{Pdb, tests::pdb};

/// A KF8 book with one part of one skeleton and an NCX index with these entries: tag 1
/// is the position, tag 3 the label in `cncx`.
fn book(entries: &[TestEntry<'_>], cncx: &[&[u8]]) -> Vec<u8> {
    let text = b"<html><body><p>Zoo text.</p></body></html>".to_vec();
    let skeleton: TestEntry<'_> = ("S", vec![(1, vec![0]), (6, vec![0, text.len() as u64])]);
    let mut records = vec![Vec::new(), text.clone()];
    let skeleton_index = records.len() as u32;
    records.extend(index_records(
        &[(1, 1, 0x01), (6, 2, 0x02)],
        &[skeleton],
        &[],
    ));
    let ncx_index = records.len() as u32;
    records.extend(index_records(&[(1, 1, 0x01), (3, 1, 0x02)], entries, cncx));
    let fields: [(usize, u32); 3] = [(0x24, 8), (0xFC, skeleton_index), (0xF4, ncx_index)];
    records[0] = record0(1, text.len(), 1, &fields, &[]);
    pdb("KF8", b"BOOKMOBI", &records)
}

fn ncx_of(data: &[u8]) -> Vec<Kf8Entry> {
    let pdb = Pdb::parse(data).expect("a Palm database");
    let section = Section::new(&pdb, 0, pdb.record_count()).expect("a book");
    let assembled = assemble(&section).expect("an assembled book");
    read_ncx(&section, &assembled)
}

/// NCX labels that share one string, in a KF8 book: each entry
/// names the same CNCX string of 1 MiB. A copy of the whole string for each entry fills
/// the memory.
#[test]
fn sec_a_long_kf8_ncx_label_is_cut() {
    let long = "L".repeat(1 << 20);
    let (cncx, offsets) = cncx_record(&[&long]);
    let entries: Vec<TestEntry<'_>> = (0..3)
        .map(|k| ("", vec![(1, vec![k]), (3, vec![offsets[0]])]))
        .collect();
    let ncx = ncx_of(&book(&entries, &[&cncx]));
    let kept: Vec<(usize, usize)> = ncx
        .iter()
        .filter_map(|e| Some((e.position?, e.label.len())))
        .collect();
    assert_eq!(
        kept,
        vec![(0, MAX_TOC_LABEL), (1, MAX_TOC_LABEL), (2, MAX_TOC_LABEL)]
    );
}

/// Repeats of one entry at one position give one entry of the table of contents.
#[test]
fn sec_repeats_of_one_kf8_ncx_entry_give_one_entry() {
    let repeats = MAX_TOC_LABELS / MAX_TOC_LABEL + 100;
    let label = "L".repeat(2 * MAX_TOC_LABEL);
    let (cncx, offsets) = cncx_record(&[&label]);
    let entries: Vec<TestEntry<'_>> = (0..repeats)
        .map(|_| ("", vec![(1, vec![0]), (3, vec![offsets[0]])]))
        .collect();
    let ncx = ncx_of(&book(&entries, &[&cncx]));
    let kept: Vec<(usize, usize)> = ncx
        .iter()
        .filter_map(|e| Some((e.position?, e.label.len())))
        .collect();
    assert_eq!(kept, vec![(0, MAX_TOC_LABEL)]);
}
