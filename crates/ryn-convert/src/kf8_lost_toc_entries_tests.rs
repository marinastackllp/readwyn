//! An NCX entry of a KF8 book can have no place in the text. It leaves the table of
//! contents, and the other entries keep their parents.

use super::*;
use crate::indx::tests::{TestEntry, cncx_record, index_records};
use crate::mobi::tests::record0;
use crate::pdb::{Pdb, tests::pdb};

/// The label, the position, the depth, and the parent. No position: the entry is lost.
type Entry = (&'static str, Option<u64>, u64, Option<u64>);

/// The table of contents of a converted KF8 book with these NCX entries. Each label
/// follows the labels of its parents. A lost entry has the tag `lost` as its position.
fn toc_with(entries: &[Entry], lost: &(u8, Vec<u64>)) -> Vec<String> {
    let text = b"<html><body><p>One</p><p>Two</p><p>Three</p><p>Four</p></body></html>";
    let labels: Vec<&str> = entries.iter().map(|e| e.0).collect();
    let (cncx, offsets) = cncx_record(&labels);
    let ncx: Vec<TestEntry<'_>> = entries
        .iter()
        .zip(&offsets)
        .map(|(&(_, position, depth, parent), &label)| {
            let place = position.map_or_else(|| lost.clone(), |p| (1, vec![p]));
            let mut tags = vec![place, (3, vec![label]), (4, vec![depth])];
            tags.extend(parent.map(|p| (21, vec![p])));
            ("", tags)
        })
        .collect();
    let mut records = vec![Vec::new(), text.to_vec()];
    let skeletons = records.len() as u32;
    records.extend(index_records(
        &[(1, 1, 0x01), (6, 2, 0x02)],
        &[("S", vec![(1, vec![0]), (6, vec![0, text.len() as u64])])],
        &[],
    ));
    let ncx_index = records.len() as u32;
    records.extend(index_records(
        &[
            (1, 1, 0x01),
            (3, 1, 0x02),
            (4, 1, 0x04),
            (6, 2, 0x08),
            (21, 1, 0x10),
        ],
        &ncx,
        &[&cncx],
    ));
    let fields = [(0x24, 8), (0xFC, skeletons), (0xF4, ncx_index)];
    records[0] = record0(1, text.len(), 1, &fields, &[]);
    let data = pdb("KF8", b"BOOKMOBI", &records);
    let pdb = Pdb::parse(&data).expect("a Palm database");
    let section = Section::new(&pdb, 0, pdb.record_count()).expect("a book");
    let book = convert(&section, &data).expect("a converted book");
    let mut out = Vec::new();
    paths(&book.toc, "", &mut out);
    out
}

/// Checks the table of contents for each kind of lost entry.
fn check(entries: &[Entry], toc: &[&str]) {
    let past_the_end = (1, vec![1_000_000]);
    let no_such_fragment = (6, vec![999, 0]);
    let no_position = (99, vec![0]);
    for lost in [past_the_end, no_such_fragment, no_position] {
        assert_eq!(
            toc_with(entries, &lost),
            toc,
            "the lost entries have {lost:?}"
        );
    }
}

fn paths(entries: &[TocEntry], above: &str, out: &mut Vec<String>) {
    for entry in entries {
        let path = format!("{above}/{}", entry.label);
        out.push(path.clone());
        paths(&entry.children, &path, out);
    }
}

#[test]
fn a_lost_entry_leaves_the_parents_of_the_later_entries() {
    check(
        &[
            ("Part One", Some(12), 0, None),
            ("Damaged", None, 0, None),
            ("Part Two", Some(32), 0, None),
            ("Chapter 1", Some(22), 1, Some(0)),
            ("Chapter 2", Some(44), 1, Some(2)),
        ],
        &[
            "/Part One",
            "/Part One/Chapter 1",
            "/Part Two",
            "/Part Two/Chapter 2",
        ],
    );
}

#[test]
fn the_children_of_a_lost_entry_go_to_its_parent() {
    check(
        &[
            ("Part One", Some(12), 0, None),
            ("Damaged", None, 1, Some(0)),
            ("Chapter 1", Some(22), 2, Some(1)),
            ("Lost Part", None, 0, None),
            ("Chapter 2", Some(44), 1, Some(3)),
        ],
        &["/Part One", "/Part One/Chapter 1", "/Chapter 2"],
    );
}

#[test]
fn a_child_by_depth_of_a_lost_part_does_not_join_the_part_before() {
    check(
        &[
            ("Part One", Some(12), 0, None),
            ("Chapter 1", Some(22), 1, None),
            ("Lost Part", None, 0, None),
            ("Chapter 2", Some(44), 1, None),
        ],
        &["/Part One", "/Part One/Chapter 1", "/Chapter 2"],
    );
}
