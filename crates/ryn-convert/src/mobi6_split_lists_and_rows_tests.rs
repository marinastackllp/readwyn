//! A chapter split inside a list or a table: the reader shows the numbers of the items and
//! the columns of the cells as in one chapter.

use super::*;
use crate::mobi::tests::record0;
use crate::pdb::{Pdb, tests::pdb};
use ryn_api::{Inline, RenderBlock, TextBlock};

/// The blocks of each chapter that the reader shows for a MOBI 6 book with the HTML `source`.
fn in_the_reader(source: &str) -> Vec<Vec<RenderBlock>> {
    let records = vec![record0(1, 1, 1, &[], &[]), b"x".to_vec()];
    let data = pdb("Zoo Book", b"BOOKMOBI", &records);
    let pdb = Pdb::parse(&data).expect("a Palm database");
    let section = Section::new(&pdb, 0, pdb.record_count()).expect("a book");
    let book = convert_html(&section, &data, source, &[]).expect("a converted book");
    let dir = tempfile::tempdir().expect("a temporary folder");
    let path = dir.path().join("book.epub");
    std::fs::write(&path, book.into_package().write().expect("an EPUB")).expect("a file");
    let doc = ryn_reader::ReaderDoc::open(&path, &dir.path().join("images")).expect("a book");
    (0..doc.chapters().len())
        .map(|i| doc.chapter(i).expect("a chapter").blocks)
        .collect()
}

/// The first word of a block.
fn word(block: &TextBlock) -> String {
    let text: String = block
        .inlines
        .iter()
        .map(|i| match i {
            Inline::Text(run) => run.text.as_str(),
            Inline::LineBreak => " ",
        })
        .collect();
    text.split_whitespace()
        .next()
        .unwrap_or_default()
        .to_owned()
}

/// The marker and the first word of each text block, one line for each chapter.
fn items(source: &str) -> Vec<String> {
    in_the_reader(source)
        .iter()
        .map(|blocks| {
            blocks
                .iter()
                .filter_map(|b| match b {
                    RenderBlock::Text(b) => Some(match &b.marker {
                        Some(marker) => format!("{marker}{}", word(b)),
                        None => word(b),
                    }),
                    _ => None,
                })
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect()
}

const BREAK: &str = "<mbp:pagebreak/>";

#[test]
fn a_list_goes_on_with_the_next_number_after_a_page_break() {
    assert_eq!(
        items(&format!(
            "<ol><li>a</li><li>b</li>{BREAK}<li>c</li>{BREAK}<li>d</li></ol>"
        )),
        ["1.a 2.b", "3.c", "4.d"]
    );
    assert_eq!(
        items(&format!(
            "<ol start=5><li>a</li><li value=9>b</li>{BREAK}<li>c</li></ol>"
        )),
        ["5.a 9.b", "10.c"]
    );
    assert_eq!(
        items(&format!(
            "<ol><li>a<ol><li>b</li>{BREAK}<li>c</li></ol></li><li>d</li></ol>"
        )),
        ["1.a 1.b", "2.c 2.d"]
    );
}

#[test]
fn a_page_break_in_an_item_makes_no_second_item() {
    assert_eq!(
        items(&format!(
            "<ol><li>a</li><li><p>b</p>{BREAK}<p>c</p></li><li>d</li></ol>"
        )),
        ["1.a 2.b", "c 3.d"]
    );
    assert_eq!(
        items(&format!(
            "<ol><li>a</li><li type=disc value=7><p>b</p>{BREAK}<p>c</p></li><li>d</li></ol>"
        )),
        ["1.a •b", "c 8.d"]
    );
    assert_eq!(
        items(&format!(
            "<ul><li><p>a</p>{BREAK}<p>b</p></li><li>c</li></ul>"
        )),
        ["•a", "b •c"]
    );
    // The text of the item starts after the page break: the number goes with it.
    assert_eq!(
        items(&format!(
            "<ol><li>a</li><li><p>{BREAK}b</p></li><li>c</li></ol>"
        )),
        ["1.a", "2.b 3.c"]
    );
}

#[test]
fn a_list_counts_down_over_a_page_break() {
    let (nodes, head) = html::take_head(html::parse(&format!(
        "<ol reversed><li>a</li><li><p>b</p>{BREAK}<p>c</p></li><li>d</li></ol>"
    )));
    let starts: Vec<Option<String>> = build_parts(nodes, &head, "Zoo", None, &[])
        .chapters
        .iter()
        .map(|c| match c.doc.nodes.first() {
            Some(Node::Element(ol)) => ol.attr("start").map(str::to_owned),
            _ => None,
        })
        .collect();
    assert_eq!(starts, [Some("3".to_owned()), Some("2".to_owned())]);
}

#[test]
fn a_long_list_goes_on_with_the_next_number_in_the_next_chapter() {
    let note = "word ".repeat(200);
    let notes: String = (1..=300).map(|n| format!("<li>n{n} {note}</li>")).collect();
    let chapters = items(&format!("<ol>{notes}</ol>"));
    assert!(chapters.len() > 1, "the size splits the list");
    let expected: Vec<String> = (1..=300).map(|n| format!("{n}.n{n}")).collect();
    assert_eq!(chapters.join(" "), expected.join(" "));
}

#[test]
fn the_size_of_a_chapter_cuts_no_table_row() {
    let long = "word ".repeat((MAX_CHAPTER_TEXT - 10) / 5);
    let row = "<tr><td>one two three</td><td><p>b</p><p>b</p></td><td>c</td></tr>";
    let chapters = in_the_reader(&format!(
        "<p>{long}</p><table>{row}<tr><td>next</td><td>d</td><td>e</td></tr></table>"
    ));
    let rows: Vec<Vec<Vec<String>>> = chapters
        .iter()
        .map(|blocks| {
            blocks
                .iter()
                .filter_map(|b| match b {
                    RenderBlock::Table { rows, .. } => Some(rows),
                    _ => None,
                })
                .flatten()
                .map(|row| {
                    row.iter()
                        .map(|cell| cell.iter().map(word).collect::<Vec<_>>().join(" "))
                        .collect()
                })
                .collect()
        })
        .collect();
    assert_eq!(rows, [[["one", "b b", "c"]], [["next", "d", "e"]]]);
}
