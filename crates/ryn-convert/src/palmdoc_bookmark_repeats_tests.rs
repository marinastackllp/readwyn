use super::*;
use crate::pdb::{Pdb, tests::pdb};

fn mark(name: &str, offset: u32) -> Vec<u8> {
    let mut record = vec![0u8; 16];
    record[..name.len()].copy_from_slice(name.as_bytes());
    record.extend_from_slice(&offset.to_be_bytes());
    record
}

/// A PalmDOC book with one text record and these bookmark records.
fn book(marks: Vec<Vec<u8>>) -> Vec<u8> {
    let text = b"Zoo text.\n\nMore text.".to_vec();
    let mut record0 = Vec::new();
    record0.extend_from_slice(&1u16.to_be_bytes());
    record0.extend_from_slice(&0u16.to_be_bytes());
    record0.extend_from_slice(&(text.len() as u32).to_be_bytes());
    record0.extend_from_slice(&1u16.to_be_bytes());
    record0.extend_from_slice(&4096u16.to_be_bytes());
    record0.extend_from_slice(&[0, 0, 0, 0]);
    let mut records = vec![record0, text];
    records.extend(marks);
    pdb("Zoo Notes", b"TEXtREAd", &records)
}

/// A PalmDOC book of 55,000 bookmarks: many bookmarks with one name
/// at one offset. The table of contents keeps one of them.
#[test]
fn sec_a_bookmark_that_repeats_the_name_and_the_offset_of_an_earlier_one_is_dropped() {
    let mut marks: Vec<Vec<u8>> = (0..1000).map(|_| mark("Mark", 0)).collect();
    marks.push(mark("Other", 0));
    marks.push(mark("Mark", 11));
    marks.push(mark("Mark", 11));
    let data = book(marks);
    let pdb = Pdb::parse(&data).expect("a Palm database");
    let section = Section::new(&pdb, 0, pdb.record_count()).expect("a book");
    let kept: Vec<(String, usize)> = bookmarks(&section)
        .into_iter()
        .map(|b| (b.name, b.offset))
        .collect();
    assert_eq!(
        kept,
        vec![
            ("Mark".to_owned(), 0),
            ("Other".to_owned(), 0),
            ("Mark".to_owned(), 11),
        ]
    );
    let converted = convert(&section, &data).expect("a conversion");
    assert_eq!(
        converted.toc.len(),
        3,
        "one entry for each bookmark that is kept"
    );
}
