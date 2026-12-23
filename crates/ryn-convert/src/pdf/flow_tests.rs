use super::*;
use crate::pdf::layout::Piece;
use ryn_formats::pdf::FontFace;
use std::sync::Arc;

fn line(text: &str, x0: f64, x1: f64, baseline: f64, size: f64) -> Line {
    Line {
        page: 0,
        x0,
        x1,
        baseline,
        size,
        pieces: vec![Piece {
            text: text.into(),
            x0,
            x1,
            size,
            baseline,
            face: Arc::new(FontFace::default()),
            script: Script::Normal,
            space_before: false,
            link: None,
        }],
        column: 0,
        column_x0: 0.0,
        column_x1: 400.0,
    }
}

#[test]
fn finds_footnotes_at_the_bottom_of_a_page() {
    let mut lines: Vec<Line> = (0..20)
        .map(|i| {
            line(
                "body text of the page that runs on",
                50.0,
                350.0,
                100.0 + 12.0 * f64::from(i),
                10.0,
            )
        })
        .collect();
    lines.push(line("1 A note at the bottom.", 50.0, 200.0, 360.0, 8.0));
    lines.push(line("It goes on.", 50.0, 120.0, 369.0, 8.0));
    let notes = footnote_lines(&lines, 10.0, 12.0);
    assert_eq!(notes, HashSet::from([20, 21]));
    // A smaller line without a marker is not a note.
    lines[20] = line("A caption below a figure.", 50.0, 200.0, 360.0, 8.0);
    assert!(footnote_lines(&lines, 10.0, 12.0).is_empty());
}

#[test]
fn a_paragraph_runs_on_past_a_page_with_a_footnote() {
    let page = |first: bool| -> Vec<Line> {
        let mut lines: Vec<Line> = (0..10)
            .map(|i| {
                let mut l = line(
                    "text that fills the whole line of the column",
                    50.0,
                    350.0,
                    100.0 + 12.0 * f64::from(i),
                    10.0,
                );
                l.page = usize::from(!first);
                l
            })
            .collect();
        if first {
            let mut note = line("1 The note.", 50.0, 120.0, 300.0, 8.0);
            note.page = 0;
            lines.push(note);
        } else {
            lines[9].x1 = 120.0;
        }
        lines
    };
    let pages = vec![page(true), page(false)];
    let blocks = blocks(pages, &[], &[], 10.0);
    let kinds: Vec<&Kind> = blocks.iter().map(|b| &b.kind).collect();
    assert_eq!(kinds, [&Kind::Paragraph, &Kind::Note]);
    assert_eq!(blocks[0].lines.len(), 20);
}

#[test]
fn a_table_row_has_a_cell_gap() {
    let mut row = line("Overhead charges", 54.0, 140.0, 100.0, 11.0);
    let mut cell = row.pieces[0].clone();
    cell.text = "68.7 cent".into();
    cell.x0 = 415.0;
    cell.x1 = 460.0;
    row.pieces.push(cell);
    assert!(has_cell_gap(&row));
    assert!(!has_cell_gap(&line(
        "a line of text",
        54.0,
        300.0,
        100.0,
        11.0
    )));
}

#[test]
fn recognizes_leader_lines() {
    assert!(is_leader_line("Empirical spectral laws. . . . . . . . . 1"));
    assert!(is_leader_line("Preface ........ xiii"));
    assert!(!is_leader_line("He said . . . and left."));
    assert_eq!(collapse_leaders("Laws. . . . . . 6"), "Laws 6");
    assert_eq!(collapse_leaders("Wait... then"), "Wait... then");
}

#[test]
fn brackets_mark_page_numbers_of_the_printed_book() {
    assert!(is_bracketed("[15]") && is_page_number("[15]"));
    assert!(!is_bracketed("15") && !is_bracketed("[]"));
}

#[test]
fn recognizes_page_numbers() {
    for t in ["12", "- 12 -", "[xiv]", "Page 7", "(3)", "iv"] {
        assert!(is_page_number(t), "{t}");
    }
    for t in ["Chapter 1", "12 men", "Mix", "IV"] {
        assert!(!is_page_number(t), "{t}");
    }
}

#[test]
fn joins_hyphenated_words() {
    let dict = Dictionary(vec![HashSet::from(["well-known".to_owned()])]);
    assert_eq!(
        join_hyphen("a beauti-", "ful day", &dict).as_deref(),
        Some("a beauti")
    );
    assert_eq!(
        join_hyphen("the well-", "known way", &dict).as_deref(),
        Some("the well-")
    );
    assert_eq!(
        join_hyphen("Anglo-", "Saxon", &dict).as_deref(),
        Some("Anglo-")
    );
    assert_eq!(
        join_hyphen("1914-", "1918", &dict).as_deref(),
        Some("1914-")
    );
    assert_eq!(join_hyphen("1914 -", "1918", &dict), None);
    assert_eq!(
        join_hyphen("Loch Dhun\u{2212}", "bheagain na", &dict).as_deref(),
        Some("Loch Dhun")
    );
    assert_eq!(join_hyphen("text", "more", &dict), None);
}

#[test]
fn makes_furniture_keys() {
    assert_eq!(furniture_key("CHAPTER XII. 117"), "chapter");
    assert_eq!(furniture_key("THE TIME MACHINE 23"), "the time machine");
}

#[test]
fn ranks_many_heading_sizes_in_linear_time() {
    // A crafted document can give each heading a size of its own. The rank of each
    // heading must not scan the list of sizes: 100,000 headings took about 5e9 steps.
    const HEADINGS: usize = 100_000;
    let levels = ryn_test_rules::cpu::within(
        std::time::Duration::from_secs(10),
        "mark_headings of 100,000 heading sizes",
        || {
            let mut blocks: Vec<Block> = (0..HEADINGS)
                .map(|k| {
                    let size = 12.0 + 0.5 * k as f64;
                    let mut l = line("Part", 50.0, 120.0, 100.0, size);
                    l.page = k;
                    Block {
                        kind: Kind::Paragraph,
                        page: k,
                        top: 100.0 - size,
                        lines: vec![l],
                    }
                })
                .collect();
            mark_headings(&mut blocks, 10.0, 12.0);
            blocks.into_iter().map(|b| b.kind).collect::<Vec<Kind>>()
        },
    );
    // The largest size is level 1, the next level 2, and the rest stop at level 6.
    assert_eq!(levels[HEADINGS - 1], Kind::Heading(1));
    assert_eq!(levels[HEADINGS - 2], Kind::Heading(2));
    assert_eq!(levels[HEADINGS - 5], Kind::Heading(5));
    assert_eq!(levels[0], Kind::Heading(6));
}

/// The text of a paragraph of these lines in a book that holds only this paragraph.
fn paragraph(lines: &[&str]) -> String {
    let block = Block {
        kind: Kind::Paragraph,
        page: 0,
        top: 0.0,
        lines: (0u8..)
            .zip(lines)
            .map(|(i, text)| line(text, 50.0, 350.0, 100.0 + 12.0 * f64::from(i), 10.0))
            .collect(),
    };
    let dictionary = dictionary(std::slice::from_ref(&block));
    runs(&block, &dictionary)
        .into_iter()
        .map(|run| run.text)
        .collect()
}

#[test]
fn the_second_half_of_a_split_word_is_not_a_word_of_the_book() {
    assert_eq!(
        paragraph(&["he waited for a very for-", "midable enemy to come"]),
        "he waited for a very formidable enemy to come"
    );
    // "assured" occurs also inside a line.
    assert_eq!(
        paragraph(&["her self was assured and self-", "assured she went"]),
        "her self was assured and self-assured she went"
    );
}

#[test]
fn a_number_that_breaks_after_its_hyphen_gets_no_space() {
    for (lines, joined) in [
        (
            ["the long war of 1914-", "1918 was over"],
            "the long war of 1914-1918 was over",
        ),
        (
            ["the long war of 1914–", "1918 was over"],
            "the long war of 1914–1918 was over",
        ),
        (
            ["the virus COVID-", "19 spread"],
            "the virus COVID-19 spread",
        ),
        (
            ["a girl, a 19-", "year-old, came"],
            "a girl, a 19-year-old, came",
        ),
        (
            ["late in the 20th-", "century city"],
            "late in the 20th-century city",
        ),
        // The hyphen of a word that the text leaves open keeps its space.
        (["a 20-", "or 30-year loan"], "a 20- or 30-year loan"),
        (["in 1914 –", "1918 was far"], "in 1914 – 1918 was far"),
    ] {
        assert_eq!(paragraph(&lines), joined);
    }
}

#[test]
fn an_ellipsis_of_four_dots_stays_in_running_text() {
    for text in [
        "He went to the end. . . . Then he left.",
        "I do not know.... Maybe.",
        "I do not know....",
        "That was the end. . . . I",
        "Forse.... mi",
    ] {
        assert_eq!(paragraph(&[text]), text);
    }
    assert_eq!(
        paragraph(&["She was here. . . . Then", "the line ran on"]),
        "She was here. . . . Then the line ran on"
    );
    for (entry, text) in [
        ("Laws. . . . . . 6", "Laws 6"),
        ("Preface ........ xiii", "Preface xiii"),
        ("First steps ........ 1-3", "First steps 1-3"),
        ("Tables ........ A-12", "Tables A-12"),
        ("Whales ........ 12, 15", "Whales 12, 15"),
        ("Footnotes ........ 427 [289]", "Footnotes 427 [289]"),
    ] {
        assert_eq!(paragraph(&[entry]), text);
    }
    assert_eq!(
        paragraph(&["Of the end. . . . And of", "the laws. . . . . . 6"]),
        "Of the end. . . . And of the laws 6"
    );
}

#[test]
fn the_leader_dots_of_a_table_row_go() {
    let row = |texts: &[&str]| -> Vec<String> {
        let mut row = line(texts[0], 50.0, 150.0, 100.0, 10.0);
        for (i, text) in (1u8..).zip(&texts[1..]) {
            let mut cell = row.pieces[0].clone();
            cell.text = (*text).into();
            cell.x0 = 50.0 + 150.0 * f64::from(i);
            cell.x1 = cell.x0 + 100.0;
            row.pieces.push(cell);
        }
        let block = Block {
            kind: Kind::Paragraph,
            page: 0,
            top: 0.0,
            lines: vec![row],
        };
        crate::pdf::table_cells(&block)
            .unwrap()
            .iter()
            .map(|cell| runs(cell, &dictionary(&[])).remove(0).text)
            .collect()
    };
    assert_eq!(
        row(&["Tea . . . . .", "$2.50 a cup", "4 cups"]),
        ["Tea", "$2.50 a cup", "4 cups"]
    );
    assert_eq!(
        row(&["I do not know....", "He left.", "Then...."]),
        ["I do not know....", "He left.", "Then...."]
    );
    for number in ["xiii", "A-12"] {
        assert_eq!(
            row(&["Preface . . . . . . . .", number]),
            ["Preface", number]
        );
    }
}
