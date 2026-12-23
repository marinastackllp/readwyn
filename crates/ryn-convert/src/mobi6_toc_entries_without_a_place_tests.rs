use super::*;
use crate::mobi::tests::record0;
use crate::pdb::{Pdb, tests::pdb};

/// The table of contents of a MOBI 6 book of the text `text`, one line for each entry,
/// with two spaces for each level. An entry of `entries` is its label, the text at its
/// offset, and its parent.
fn contents(text: &str, entries: &[(&str, &str, Option<usize>)]) -> Vec<String> {
    let ncx = entries
        .iter()
        .map(|&(label, at, parent)| NcxEntry {
            offset: Some(text.find(at).expect("the place of the entry")),
            label: label.to_owned(),
            depth: u64::from(parent.is_some()),
            parent,
        })
        .collect();
    let records = vec![
        record0(1, text.len(), 1, &[], &[]),
        text.as_bytes().to_vec(),
    ];
    let data = pdb("Zoo Book", b"BOOKMOBI", &records);
    let pdb = Pdb::parse(&data).expect("a Palm database");
    let section = Section::new(&pdb, 0, pdb.record_count()).expect("a book");
    let book = convert_with(&section, &data, ncx).expect("a converted book");
    fn lines(entries: &[TocEntry], level: usize, out: &mut Vec<String>) {
        for e in entries {
            out.push(format!("{}{}", "  ".repeat(level), e.label));
            lines(&e.children, level + 1, out);
        }
    }
    let mut out = Vec::new();
    lines(&book.toc, 0, &mut out);
    out
}

#[test]
fn an_entry_that_names_the_head_stays_and_each_chapter_is_under_its_part() {
    let text = "<html><head><title>Zoo</title><guide></guide></head><body><p>Part 1</p>\
                <p>Part 2</p><p>Chapter 1</p><p>Chapter 2</p></body></html>";
    for head in ["<title>", "Zoo", "<guide>"] {
        let toc = contents(
            text,
            &[
                ("Title page", head, None),
                ("Part One", "Part 1", None),
                ("Part Two", "Part 2", None),
                ("Chapter 1", "Chapter 1", Some(1)),
                ("Chapter 2", "Chapter 2", Some(2)),
            ],
        );
        assert_eq!(
            toc,
            [
                "Title page",
                "Part One",
                "  Chapter 1",
                "Part Two",
                "  Chapter 2"
            ],
            "the first entry names {head}"
        );
    }
}

#[test]
fn the_children_of_an_entry_without_a_place_go_to_its_parent() {
    let text = "<html><body><p>Part 1</p><script>var zoo;</script><p>Chapter 1</p>\
                <p>Part 2</p><p>Chapter 2</p></body></html>";
    let toc = contents(
        text,
        &[
            ("Part One", "Part 1", None),
            ("Lost", "zoo", Some(0)),
            ("Chapter 1", "Chapter 1", Some(1)),
            ("Part Two", "Part 2", None),
            ("Chapter 2", "Chapter 2", Some(3)),
        ],
    );
    assert_eq!(toc, ["Part One", "  Chapter 1", "Part Two", "  Chapter 2"]);
}

#[test]
fn the_children_of_a_lost_entry_at_the_top_go_to_the_top() {
    let text = "<html><body><p>Part 1</p><script>var zoo;</script><p>Chapter 1</p>\
                <p>Chapter 2</p></body></html>";
    let toc = contents(
        text,
        &[
            ("Part One", "Part 1", None),
            ("Lost", "zoo", None),
            ("Chapter 1", "Chapter 1", Some(1)),
            ("Chapter 2", "Chapter 2", Some(1)),
        ],
    );
    assert_eq!(toc, ["Part One", "Chapter 1", "Chapter 2"]);
}

/// The labels of the table of contents of a book with the entries `ncx` and a contents page
/// that links one chapter with the HTML `link`.
fn contents_page(link: &str, ncx: Vec<NcxEntry>) -> Vec<String> {
    let page = |at: usize, chapter: usize| {
        format!(
            "<html><head><guide><reference type='toc' filepos='{at:010}'/></guide></head>\
             <body><p>Contents</p><a filepos='{chapter:010}'>{link}</a>\
             <p>The text</p></body></html>"
        )
    };
    let draft = page(0, 0);
    let place = |text: &str| draft.find(text).expect("the text");
    let text = page(place("<p>Contents"), place("<p>The text"));
    let records = vec![record0(1, text.len(), 1, &[], &[]), text.into_bytes()];
    let data = pdb("Zoo Book", b"BOOKMOBI", &records);
    let pdb = Pdb::parse(&data).expect("a Palm database");
    let section = Section::new(&pdb, 0, pdb.record_count()).expect("a book");
    let book = convert_with(&section, &data, ncx).expect("a converted book");
    book.toc.into_iter().map(|e| e.label).collect()
}

#[test]
fn a_book_whose_entries_have_no_position_takes_the_contents_from_its_contents_page() {
    let lost = NcxEntry {
        offset: None,
        label: String::new(),
        depth: 0,
        parent: None,
    };
    assert_eq!(contents_page("Chapter 1", vec![lost]), ["Chapter 1"]);
}

#[test]
fn a_link_of_two_lines_on_the_contents_page_keeps_its_words_apart() {
    assert_eq!(
        contents_page("CHAPTER I<br/>The Storm", Vec::new()),
        ["CHAPTER I The Storm"]
    );
}
