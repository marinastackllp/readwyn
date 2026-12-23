use super::*;
use crate::indx::tests::{TestEntry, cncx_record, index_records};
use crate::mobi::tests::record0;
use crate::pdb::{Pdb, tests::pdb};

/// An offset inside a script has no place in the converted book, so its entry is lost.
#[test]
fn a_kf8_chapter_stays_under_its_part_after_an_entry_without_a_place() {
    let text = "<html><body><script>var zoo;</script><p>Part 1</p><p>Part 2</p>\
                <p>Chapter 1</p><p>Chapter 2</p></body></html>";
    let (cncx, labels) = cncx_record(&["Lost", "Part One", "Part Two", "One", "Two"]);
    let entry = |label: usize, at: &str, parent: Option<u64>| -> TestEntry<'static> {
        let offset = text.find(at).expect("the place of the entry") as u64;
        let mut tags = vec![(1, vec![offset]), (3, vec![labels[label]])];
        tags.extend(parent.map(|p| (21, vec![p])));
        ("", tags)
    };
    let entries = [
        entry(0, "zoo", None),
        entry(1, "Part 1", None),
        entry(2, "Part 2", None),
        entry(3, "Chapter 1", Some(1)),
        entry(4, "Chapter 2", Some(2)),
    ];
    let skeleton: TestEntry<'_> = ("", vec![(1, vec![0]), (6, vec![0, text.len() as u64])]);
    let mut records = vec![Vec::new(), text.as_bytes().to_vec()];
    records.extend(index_records(
        &[(1, 1, 0x01), (6, 2, 0x02)],
        &[skeleton],
        &[],
    ));
    let ncx_index = records.len() as u32;
    records.extend(index_records(
        &[(1, 1, 0x01), (3, 1, 0x02), (21, 1, 0x04)],
        &entries,
        &[&cncx],
    ));
    let fields = [(0x24, 8), (0xFC, 2), (0xF4, ncx_index)];
    records[0] = record0(1, text.len(), 1, &fields, &[]);
    let data = pdb("Zoo Book", b"BOOKMOBI", &records);
    let pdb = Pdb::parse(&data).expect("a Palm database");
    let section = Section::new(&pdb, 0, pdb.record_count()).expect("a book");
    let book = convert(&section, &data).expect("a converted book");
    let toc: Vec<(&str, Vec<&str>)> = book
        .toc
        .iter()
        .map(|part| {
            let chapters = part.children.iter().map(|c| c.label.as_str()).collect();
            (part.label.as_str(), chapters)
        })
        .collect();
    assert_eq!(toc, [("Part One", vec!["One"]), ("Part Two", vec!["Two"])]);
}
