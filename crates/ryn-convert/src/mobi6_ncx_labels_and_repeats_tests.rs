use super::*;
use crate::indx::tests::{TestEntry, cncx_record, index_records};
use crate::mobi::tests::record0;
use crate::pdb::{Pdb, tests::pdb};

/// A MOBI 6 book with one text record and an NCX index (record 2) with these entries:
/// tag 1 is the offset, tag 3 the label in `cncx`.
fn book(entries: &[TestEntry<'_>], cncx: &[&[u8]]) -> Vec<u8> {
    let text = b"<p>Zoo text.</p>".to_vec();
    let mut records = vec![record0(1, text.len(), 1, &[(0xF4, 2)], &[]), text];
    records.extend(index_records(&[(1, 1, 0x01), (3, 1, 0x02)], entries, cncx));
    pdb("Zoo Book", b"BOOKMOBI", &records)
}

fn ncx_of(data: &[u8]) -> Vec<NcxEntry> {
    let pdb = Pdb::parse(data).expect("a Palm database");
    let section = Section::new(&pdb, 0, pdb.record_count()).expect("a book");
    read_ncx(&section).expect("an NCX index")
}

/// NCX labels that share one string: each entry names the
/// same CNCX string of 1 MiB. A copy of the whole string for each entry fills the memory.
#[test]
fn sec_a_long_ncx_label_is_cut() {
    // "x" and then two-byte characters: the cut falls inside a character.
    let long = format!("x{}", "é".repeat(1 << 19));
    let (cncx, offsets) = cncx_record(&[&long]);
    let entries: Vec<TestEntry<'_>> = (0..3)
        .map(|k| ("", vec![(1, vec![k]), (3, vec![offsets[0]])]))
        .collect();
    let ncx = ncx_of(&book(&entries, &[&cncx]));
    assert_eq!(ncx.len(), 3, "each entry has its own place");
    for entry in &ncx {
        assert!(
            entry.label.len() <= MAX_TOC_LABEL,
            "a label keeps {} bytes",
            entry.label.len()
        );
        assert!(entry.label.starts_with("xéé"), "the label keeps its start");
        assert!(
            !entry.label.contains('\u{FFFD}'),
            "the cut keeps whole characters"
        );
    }
}

#[test]
fn sec_the_labels_of_one_table_of_contents_share_a_budget() {
    const ENTRIES: u64 = 10_000;
    let label = "a".repeat(MAX_TOC_LABEL);
    let (cncx, offsets) = cncx_record(&[&label]);
    let entries: Vec<TestEntry<'_>> = (0..ENTRIES)
        .map(|k| ("", vec![(1, vec![k]), (3, vec![offsets[0]])]))
        .collect();
    let ncx = ncx_of(&book(&entries, &[&cncx]));
    assert_eq!(ncx.len(), ENTRIES as usize, "each entry has its own place");
    let total: usize = ncx.iter().map(|e| e.label.len()).sum();
    assert!(
        total <= MAX_TOC_LABELS + ncx.len() * MIN_TOC_LABEL,
        "the labels keep {total} bytes"
    );
    assert!(
        ncx.iter().all(|e| e.label.len() >= MIN_TOC_LABEL),
        "each label keeps its start"
    );
    assert_eq!(ncx[0].label, label, "the first labels stay whole");
}

/// An NCX of 126,000 entries: many entries without a label at
/// the same offset. The table of contents keeps one of them.
#[test]
fn sec_an_entry_that_repeats_the_label_and_the_place_of_an_earlier_one_is_dropped() {
    let (cncx, offsets) = cncx_record(&["One", "Two"]);
    let mut entries: Vec<TestEntry<'_>> = (0..5).map(|_| ("", vec![(1, vec![0])])).collect();
    entries.push(("", vec![(1, vec![0]), (3, vec![offsets[0]])]));
    entries.push(("", vec![(1, vec![4]), (3, vec![offsets[0]])]));
    entries.push(("", vec![(1, vec![4]), (3, vec![offsets[1]])]));
    entries.push(("", vec![(1, vec![4]), (3, vec![offsets[1]])]));
    let ncx = ncx_of(&book(&entries, &[&cncx]));
    let kept: Vec<(usize, &str)> = ncx
        .iter()
        .filter_map(|e| Some((e.offset?, e.label.as_str())))
        .collect();
    assert_eq!(kept, vec![(0, ""), (0, "One"), (4, "One"), (4, "Two")]);
}

#[test]
fn the_parent_of_an_entry_names_its_place_after_the_repeats_are_dropped() {
    let (cncx, offsets) = cncx_record(&["Part", "Chapter"]);
    let parent_tags = [(1, 1, 0x01), (3, 1, 0x02), (21, 1, 0x04)];
    let entries: Vec<TestEntry<'_>> = vec![
        ("", vec![(1, vec![0]), (3, vec![offsets[0]])]),
        // A repeat of entry 0.
        ("", vec![(1, vec![0]), (3, vec![offsets[0]])]),
        // A child of the repeat: a child of entry 0.
        ("", vec![(1, vec![4]), (3, vec![offsets[1]]), (21, vec![1])]),
        // A child of entry 2, which is entry 1 of the table of contents.
        ("", vec![(1, vec![8]), (3, vec![offsets[1]]), (21, vec![2])]),
    ];
    let text = b"<p>Zoo text.</p>".to_vec();
    let mut records = vec![record0(1, text.len(), 1, &[(0xF4, 2)], &[]), text];
    records.extend(index_records(&parent_tags, &entries, &[&cncx]));
    let ncx = ncx_of(&pdb("Zoo Book", b"BOOKMOBI", &records));
    let parents: Vec<Option<usize>> = ncx.iter().map(|e| e.parent).collect();
    assert_eq!(parents, vec![None, Some(0), Some(1)]);
}

/// NCX labels that share one string: 16,000 entries at one
/// offset name one CNCX string of 1 MiB. The repeats are left out before their labels
/// count against `MAX_TOC_LABELS`, so no later repeat gets a shorter label that differs
/// from the first one: two entries at one place stop a split of the book.
#[test]
fn sec_repeats_of_one_long_label_at_one_place_give_one_entry() {
    let entries_count = MAX_TOC_LABELS / MAX_TOC_LABEL + 100;
    let label = "L".repeat(2 * MAX_TOC_LABEL);
    let (cncx, offsets) = cncx_record(&[&label]);
    let entries: Vec<TestEntry<'_>> = (0..entries_count)
        .map(|_| ("", vec![(1, vec![0]), (3, vec![offsets[0]])]))
        .collect();
    let ncx = ncx_of(&book(&entries, &[&cncx]));
    let kept: Vec<(usize, usize)> = ncx
        .iter()
        .filter_map(|e| Some((e.offset?, e.label.len())))
        .collect();
    assert_eq!(kept, vec![(0, MAX_TOC_LABEL)]);
}

/// A repeat that is left out does not use the budget of the labels: the labels of the
/// entries after it stay whole.
#[test]
fn sec_a_repeat_that_is_left_out_uses_no_budget_of_the_labels() {
    let repeats = MAX_TOC_LABELS / MAX_TOC_LABEL + 100;
    let long = "L".repeat(MAX_TOC_LABEL);
    let last = "N".repeat(MAX_TOC_LABEL);
    let (cncx, offsets) = cncx_record(&[&long, &last]);
    let mut entries: Vec<TestEntry<'_>> = (0..repeats)
        .map(|_| ("", vec![(1, vec![0]), (3, vec![offsets[0]])]))
        .collect();
    entries.push(("", vec![(1, vec![4]), (3, vec![offsets[1]])]));
    let ncx = ncx_of(&book(&entries, &[&cncx]));
    let kept: Vec<(usize, &str)> = ncx
        .iter()
        .filter_map(|e| Some((e.offset?, e.label.as_str())))
        .collect();
    assert_eq!(kept, vec![(0, long.as_str()), (4, last.as_str())]);
}
