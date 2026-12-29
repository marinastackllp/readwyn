use super::*;
use crate::indx::tests::{TestEntry, index_records};
use crate::mobi::tests::record0;
use crate::pdb::{Pdb, tests::pdb};

fn convert_parts(parts: &[u8], length: usize, max_parts: usize) -> Book {
    let skeletons: Vec<TestEntry<'_>> = (0..parts.len() / length)
        .map(|i| {
            let place = vec![(i * length) as u64, length as u64];
            ("", vec![(1, vec![0]), (6, place)])
        })
        .collect();
    let mut records = vec![Vec::new(), parts.to_vec()];
    records.extend(index_records(
        &[(1, 1, 0x01), (6, 2, 0x02)],
        &skeletons,
        &[],
    ));
    records[0] = record0(1, parts.len(), 1, &[(0x24, 8), (0xFC, 2)], &[]);
    let data = pdb("Many Parts", b"BOOKMOBI", &records);
    let pdb = Pdb::parse(&data).expect("a Palm database");
    let section = Section::new(&pdb, 0, pdb.record_count()).expect("a book");
    convert_within(&section, &data, max_parts).expect("a converted book")
}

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
    let letters: Vec<u8> = (b'a'..=b'z').collect();
    let book = convert_parts(&letters, 1, 10);
    assert_eq!(book.chapters.len(), 9, "three parts go into one chapter");
    let words: Vec<String> = letters.iter().map(|&b| char::from(b).to_string()).collect();
    assert_eq!(
        text_of(&book),
        words.join(" "),
        "the text of each part stays a text of its own"
    );
}

#[test]
fn joined_parts_keep_their_styles_and_body_attributes() {
    let one = "<style>.a{color:red}</style><body dir=\"rtl\">x</body>";
    let two = "<style>.b{color:red}</style><body dir=\"ltr\">y</body>";
    let book = convert_parts([one, two].concat().as_bytes(), one.len(), 1);
    assert_eq!(book.chapters.len(), 1);
    let doc = &book.chapters[0].doc;
    assert_eq!(doc.styles.len(), 2, "{:?}", doc.styles);
    let xhtml = doc.to_xhtml();
    for direction in ["dir=\"rtl\"", "dir=\"ltr\""] {
        assert!(xhtml.contains(direction), "{direction} is lost: {xhtml}");
    }
}
