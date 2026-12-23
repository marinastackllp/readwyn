//! A KF8 book with thousands of skeletons of one byte: a chapter for each gives more
//! files than an EPUB reader opens.

use super::*;
use crate::indx::tests::{TestEntry, index_records};
use crate::mobi::tests::record0;
use crate::mobi6::MAX_PARTS;
use crate::pdb::{Pdb, tests::pdb};

/// The skeleton index of `count` parts of `length` bytes each. A data record holds 1,000
/// entries, because the offset of an entry in its record has 16 bits.
fn skeleton_index(count: usize, length: usize) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    for first in (0..count).step_by(1_000) {
        let entries: Vec<TestEntry<'_>> = (first..count.min(first + 1_000))
            .map(|i| {
                let start = (i * length) as u64;
                ("", vec![(1, vec![0]), (6, vec![start, length as u64])])
            })
            .collect();
        let mut records = index_records(&[(1, 1, 0x01), (6, 2, 0x02)], &entries, &[]);
        out.push(records.pop().expect("the data record"));
        if first == 0 {
            out.insert(0, records.remove(0));
        }
    }
    let data_records = (out.len() - 1) as u32;
    out[0][24..28].copy_from_slice(&data_records.to_be_bytes());
    out
}

fn convert_parts(parts: &[u8], length: usize) -> Book {
    let mut records = vec![Vec::new(), parts.to_vec()];
    records.extend(skeleton_index(parts.len() / length, length));
    records[0] = record0(1, parts.len(), 1, &[(0x24, 8), (0xFC, 2)], &[]);
    let data = pdb("Many Parts", b"BOOKMOBI", &records);
    let pdb = Pdb::parse(&data).expect("a Palm database");
    let section = Section::new(&pdb, 0, pdb.record_count()).expect("a book");
    convert(&section, &data).expect("a converted book")
}

/// The canonical texts of the chapters, joined by one space.
fn text_of(book: &Book) -> String {
    let texts: Vec<String> = book
        .chapters
        .iter()
        .map(|c| ryn_formats::ChapterText::parse(&c.doc.to_xhtml()).text())
        .collect();
    texts.join(" ")
}

#[test]
fn sec_many_small_parts_give_a_bounded_count_of_chapters_with_the_whole_text() {
    let letters: Vec<u8> = (b'a'..=b'z').cycle().take(MAX_PARTS * 2 + 7).collect();
    let book = convert_parts(&letters, 1);
    assert!(
        book.chapters.len() <= MAX_PARTS,
        "{} parts give {} chapters",
        letters.len(),
        book.chapters.len()
    );
    let words: Vec<String> = letters.iter().map(|&b| char::from(b).to_string()).collect();
    assert!(
        text_of(&book) == words.join(" "),
        "the chapters do not hold the text of each part as a text of its own"
    );
}

#[test]
fn joined_parts_keep_their_styles_and_body_attributes() {
    let one = "<style>.a{color:red}</style><body dir=\"rtl\">x</body>";
    let two = "<style>.b{color:red}</style><body dir=\"ltr\">y</body>";
    let book = convert_parts([one, two].concat().repeat(MAX_PARTS).as_bytes(), one.len());
    assert_eq!(book.chapters.len(), MAX_PARTS);
    let doc = &book.chapters[MAX_PARTS - 1].doc;
    assert_eq!(doc.styles.len(), 2, "{:?}", doc.styles);
    let xhtml = doc.to_xhtml();
    for direction in ["dir=\"rtl\"", "dir=\"ltr\""] {
        assert!(xhtml.contains(direction), "{direction} is lost: {xhtml}");
    }
}
