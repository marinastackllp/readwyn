use super::*;
use crate::indx::tests::{TestEntry, index_records};
use crate::mobi::tests::record0;
use crate::pdb::{Pdb, tests::pdb};

const SKELETON_INDEX: u32 = 2;

const HEAD_COPIES: usize = crate::mobi6::MAX_HEAD_COPIES;

fn book(text: &[u8], skeletons: &[TestEntry<'_>], title: &[u8]) -> Vec<u8> {
    let fields: Vec<(usize, u32)> = vec![(0x24, 8), (0xFC, SKELETON_INDEX)];
    let mut records = vec![Vec::new(), text.to_vec()];
    records.extend(index_records(&[(1, 1, 0x01), (6, 2, 0x02)], skeletons, &[]));
    records[0] = record0(1, text.len(), 1, &fields, &[(503, title)]);
    pdb("Many Parts", b"BOOKMOBI", &records)
}

fn convert_book(data: &[u8]) -> Book {
    let pdb = Pdb::parse(data).unwrap();
    let section = Section::new(&pdb, 0, pdb.record_count()).unwrap();
    convert(&section, data).unwrap()
}

#[test]
fn sec_empty_skeletons_become_no_chapters() {
    let part: &[u8] = b"<html><head><title>Zoo</title></head><body><p>Zoo text.</p></body></html>";
    let mut skeletons: Vec<TestEntry<'_>> = (0..16_000).map(|_| ("", Vec::new())).collect();
    skeletons.push(("", vec![(1, vec![0]), (6, vec![0, part.len() as u64])]));
    let title = vec![b'T'; 64 << 10];
    let converted = convert_book(&book(part, &skeletons, &title));
    assert_eq!(
        converted.chapters.len(),
        1,
        "empty skeletons became chapters"
    );
    let titles: usize = converted.chapters.iter().map(|c| c.doc.title.len()).sum();
    assert!(
        titles <= HEAD_COPIES,
        "the chapters repeat {titles} bytes of title"
    );
}

#[test]
fn sec_the_chapters_of_many_parts_share_the_cap_of_the_title() {
    const PARTS: usize = 260;
    let part: &[u8] = b"<html><body><p>Zoo text.</p></body></html>";
    let book_of = |parts: usize, title: &[u8]| {
        let skeletons: Vec<TestEntry<'_>> = (0..parts)
            .map(|i| {
                let start = (i * part.len()) as u64;
                ("", vec![(1, vec![0]), (6, vec![start, part.len() as u64])])
            })
            .collect();
        convert_book(&book(&part.repeat(parts), &skeletons, title))
    };
    let converted = book_of(PARTS, &[b'T'; 64 << 10]);
    assert_eq!(converted.chapters.len(), PARTS);
    let titles: usize = converted.chapters.iter().map(|c| c.doc.title.len()).sum();
    assert!(
        titles <= HEAD_COPIES,
        "{PARTS} chapters repeat {titles} bytes of a title of 64 KiB"
    );

    let converted = book_of(2, b"Zoo Book");
    assert!(converted.chapters.iter().all(|c| c.doc.title == "Zoo Book"));
}
