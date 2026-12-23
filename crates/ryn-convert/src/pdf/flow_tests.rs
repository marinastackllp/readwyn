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
            starts: Vec::new(),
            links: Vec::new(),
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
    for t in ["12", "- 12 -", "[xiv]", "Page 7", "p. 7", "(3)", "iv"] {
        assert!(is_page_number(t), "{t}");
    }
    for t in [
        "Chapter 1",
        "12 men",
        "Mix",
        "IV",
        "ill.",
        "vivid.",
        "12 34 56",
    ] {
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

/// A page of 20 lines of text, 12 points apart, whose last line holds `last`.
fn text_page(last: &str) -> Vec<Line> {
    (0..20)
        .map(|i| {
            let text = if i == 19 { last } else { "text of the page" };
            line(text, 50.0, 350.0, 100.0 + 12.0 * f64::from(i), 10.0)
        })
        .collect()
}

/// The texts that `remove_furniture` leaves of each page, without the lines of
/// `text_page` that say nothing.
fn left_texts(mut pages: Vec<Vec<Line>>) -> Vec<Vec<String>> {
    remove_furniture(&mut pages);
    pages
        .iter()
        .map(|lines| {
            let texts = lines.iter().map(Line::text);
            texts.filter(|t| t != "text of the page").collect()
        })
        .collect()
}

#[test]
fn a_short_last_line_of_the_text_is_no_page_number() {
    for last in ["1865.", "ill.", "civil.", "12 34 56"] {
        let mut page = text_page(last);
        assert_eq!(left_texts(vec![page.clone()]), [[last]]);
        page.push(line("12", 195.0, 205.0, 368.0, 10.0));
        assert_eq!(left_texts(vec![page]), [[last]]);
    }
    // The same at the top of a page.
    let mut page = text_page("the end");
    page[0].pieces[0].text = "1865.".into();
    assert_eq!(left_texts(vec![page]), [["1865.", "the end"]]);
}

#[test]
fn page_numbers_close_to_the_text_go() {
    let pages = (12..15)
        .map(|n| {
            let mut page = text_page("the end");
            page.push(line(&n.to_string(), 195.0, 205.0, 342.0, 10.0));
            page
        })
        .collect();
    assert_eq!(left_texts(pages), [["the end"]; 3]);
}

/// The pages of a book: for each, the number at the top with its size, and the number at
/// the foot.
fn numbered_pages(numbers: &[(&str, f64, &str)]) -> Vec<Vec<Line>> {
    numbers
        .iter()
        .map(|&(top, size, foot)| {
            let mut page = text_page("the end");
            if !top.is_empty() {
                page.insert(0, line(top, 195.0, 205.0, 60.0, size));
            }
            if !foot.is_empty() {
                page.push(line(foot, 195.0, 205.0, 368.0, 9.0));
            }
            page
        })
        .collect()
}

#[test]
fn a_chapter_number_at_the_top_of_a_page_stays() {
    for size in [10.0, 20.0] {
        let pages = numbered_pages(&[
            ("1", size, "7"),
            ("", size, "8"),
            ("2", size, "9"),
            ("", size, "10"),
        ]);
        assert_eq!(
            left_texts(pages),
            [
                vec!["1", "the end"],
                vec!["the end"],
                vec!["2", "the end"],
                vec!["the end"]
            ]
        );
    }
    // Chapter 1 starts on page 1, and the page numbers have the size of the text.
    let mut pages = numbered_pages(&[("1", 10.0, "1"), ("", 10.0, "2"), ("", 10.0, "3")]);
    for page in &mut pages {
        page.last_mut().unwrap().size = 10.0;
    }
    assert_eq!(
        left_texts(pages),
        [vec!["1", "the end"], vec!["the end"], vec!["the end"]]
    );
    // The page number stands above the number of the chapter.
    for size in [10.0, 20.0] {
        let mut pages = numbered_pages(&[("1", size, ""), ("", size, ""), ("", size, "")]);
        for (page, number) in pages.iter_mut().zip(["7", "8", "9"]) {
            page.insert(0, line(number, 195.0, 205.0, 30.0, 10.0));
        }
        assert_eq!(
            left_texts(pages),
            [vec!["1", "the end"], vec!["the end"], vec!["the end"]]
        );
    }
    // A chapter on each page, as in a book of poems.
    let pages = numbered_pages(&[("1", 20.0, "7"), ("2", 20.0, "8"), ("3", 20.0, "9")]);
    assert_eq!(
        left_texts(pages),
        [["1", "the end"], ["2", "the end"], ["3", "the end"]]
    );
    // A page that holds only the number of a part and the page number.
    let mut pages = numbered_pages(&[("", 20.0, "6"), ("1", 20.0, "7"), ("", 20.0, "8")]);
    pages[1].retain(|l| ["1", "7"].contains(&l.text().as_str()));
    assert_eq!(left_texts(pages), [["the end"], ["1"], ["the end"]]);
}

#[test]
fn large_page_numbers_go() {
    let pages = numbered_pages(&[("7", 14.0, ""), ("8", 14.0, ""), ("9", 14.0, "")]);
    assert_eq!(left_texts(pages), [["the end"]; 3]);
    // The first page of a chapter has its page number at the foot.
    let mut pages = numbered_pages(&[("7", 14.0, ""), ("", 14.0, "8"), ("9", 14.0, "")]);
    pages[1].last_mut().unwrap().size = 14.0;
    assert_eq!(left_texts(pages), [["the end"]; 3]);
    // The number of the chapter at the top of each page.
    let pages = numbered_pages(&[("3", 14.0, "7"), ("3", 14.0, "8"), ("3", 14.0, "9")]);
    assert_eq!(left_texts(pages), [["the end"]; 3]);
}

#[test]
fn chinese_and_japanese_lines_join_without_a_space() {
    for (lines, joined) in [
        (
            ["他生活在中华人民共", "和国的首都"],
            "他生活在中华人民共和国的首都",
        ),
        (["東京に行きまし", "た。"], "東京に行きました。"),
        (["他说：“你好。”", "然后走了"], "他说：“你好。”然后走了"),
        (["他想了想……", "“走吧”"], "他想了想……“走吧”"),
        (["他是约翰·", "史密斯先生"], "他是约翰·史密斯先生"),
        (["나는 학교에", "갔다"], "나는 학교에 갔다"),
        (["the word “home”", "家 is"], "the word “home” 家 is"),
        (["他在 Berlin", "工作"], "他在 Berlin 工作"),
    ] {
        assert_eq!(paragraph(&lines), joined);
    }
}

/// The text of a book of these pages, each with 20 full lines, of which the last (the
/// first) line is the given one, and the marks of its page numbers.
fn text_over_pages(pages: &[(&str, &str, &[&str])]) -> String {
    let markers: Vec<Vec<String>> = pages
        .iter()
        .map(|(_, _, marks)| marks.iter().map(|m| (*m).to_owned()).collect())
        .collect();
    let pages = pages
        .iter()
        .enumerate()
        .map(|(p, (first, last, _))| {
            let mut page = text_page(last);
            page[0].pieces[0].text = (*first).into();
            for line in &mut page {
                line.page = p;
            }
            page
        })
        .collect();
    let blocks = blocks(pages, &[], &markers, 10.0);
    assert_eq!(blocks.len(), 1);
    let runs = runs(&blocks[0], &dictionary(&blocks));
    runs.into_iter().map(|run| run.text).collect()
}

#[test]
fn a_page_number_in_brackets_stands_after_a_word_split_over_the_pages() {
    for (last, first, joined) in [
        (
            "it was a beauti-",
            "ful day",
            "it was a beautiful [15] day ",
        ),
        (
            "the war of 1914–",
            "1918 was",
            "the war of 1914–1918 [15] was ",
        ),
        ("it was a beauti-", "ful", "it was a beautiful [15] "),
        ("it was a nice", "day", "it was a nice [15] day "),
        ("and he came –", "he went", "and he came – [15] he went "),
    ] {
        let text = text_over_pages(&[("a", last, &["[15]"]), (first, "end", &[])]);
        assert!(text.contains(joined), "{text}");
    }
    let text = text_over_pages(&[
        ("a", "a beauti-", &["[15]", "[16]"]),
        ("ful day", "the end-", &["[17]"]),
    ]);
    assert!(text.contains("a beautiful [15] [16] day "), "{text}");
    assert!(text.ends_with("the end- [17]"), "{text}");
}

#[test]
fn a_link_keeps_its_words_beside_a_page_number_in_brackets() {
    let mut pages = vec![text_page("a beauti-"), text_page("the end")];
    for line in &mut pages[1] {
        line.page = 1;
    }
    let piece = &mut pages[1][0].pieces[0];
    piece.text = "ful day at sea".into();
    piece.links = vec![(0..3, 1), (4..10, 2)];
    let blocks = blocks(pages, &[], &[vec!["[15]".to_owned()]], 10.0);
    let runs = runs(&blocks[0], &dictionary(&blocks));
    let linked: Vec<(&str, usize)> = runs
        .iter()
        .filter_map(|run| Some((run.text.as_str(), run.link?)))
        .collect();
    assert_eq!(linked, [("ful", 1), ("day at", 2)]);
}

#[test]
fn the_page_numbers_of_a_page_without_text_keep_their_order() {
    let mut pages = vec![text_page("a beauti-"), Vec::new(), text_page("the end")];
    pages[2][0].pieces[0].text = "ful day".into();
    for line in &mut pages[2] {
        line.page = 2;
    }
    let markers = ["[15]", "[16]", "[17]"].map(|m| vec![m.to_owned()]);
    let blocks = blocks(pages, &[], &markers, 10.0);
    let dictionary = dictionary(&blocks);
    let runs = blocks.iter().flat_map(|b| runs(b, &dictionary));
    let text: String = runs.map(|run| run.text).collect();
    assert!(text.contains("a beautiful [15] [16] day "), "{text}");
    assert!(text.ends_with("the end [17]"), "{text}");
}

#[test]
fn the_only_text_of_a_page_is_no_running_header() {
    let sentences = [
        "one", "two", "three", "four", "five", "six", "seven", "eight",
    ]
    .map(|n| format!("Here sat animal number {n}."));
    // Pages with one sentence and a page number.
    let page = |n: usize, text: &str| {
        vec![
            line(text, 50.0, 350.0, 100.0, 14.0),
            line(&n.to_string(), 195.0, 205.0, 580.0, 9.0),
        ]
    };
    let pages = sentences.iter().zip(1..).map(|(s, n)| page(n, s)).collect();
    assert_eq!(left_texts(pages), sentences.each_ref().map(|s| [s.clone()]));
    // Pages with a sentence at the top and at the bottom.
    let pages = sentences
        .iter()
        .map(|s| {
            vec![
                line(s, 50.0, 350.0, 50.0, 14.0),
                line(&format!("{s} It ran."), 50.0, 350.0, 500.0, 14.0),
            ]
        })
        .collect();
    let both = sentences
        .each_ref()
        .map(|s| [s.clone(), format!("{s} It ran.")]);
    assert_eq!(left_texts(pages), both);
}

#[test]
fn a_running_header_that_differs_on_each_page_goes() {
    let titles = ["aa", "bb", "ee", "ff", "gg", "hh"];
    let mut pages: Vec<Vec<Line>> = titles
        .iter()
        .map(|title| {
            let mut page = text_page("the end");
            page.insert(0, line(title, 50.0, 150.0, 60.0, 10.0));
            page
        })
        .collect();
    let mut left = vec![vec!["the end".to_owned()]; 6];
    // Pages with a plate: the header and a caption.
    for title in ["jj", "kk", "nn", "oo", "pp", "qq", "rr", "ss", "tt", "uu"] {
        pages.push(vec![
            line(title, 50.0, 150.0, 60.0, 10.0),
            line("The caption of a plate.", 50.0, 250.0, 400.0, 10.0),
        ]);
        left.push(vec!["The caption of a plate.".to_owned()]);
    }
    assert_eq!(left_texts(pages), left);
}

/// The text of a book whose pages have these numbers in the left margin, or in the right
/// one after a ">", one at every second line.
fn text_beside_numbers(pages: &[&[&str]]) -> String {
    let pages = pages
        .iter()
        .enumerate()
        .map(|(p, numbers)| {
            let mut page = text_page("the end");
            for line in &mut page {
                line.page = p;
            }
            for (line, number) in page.iter_mut().step_by(2).zip(*numbers) {
                let mut piece = line.pieces[0].clone();
                if let Some(number) = number.strip_prefix('>') {
                    piece.text = number.into();
                    piece.space_before = true;
                    (piece.x0, piece.x1) = (360.0, 380.0);
                    line.pieces.push(piece);
                    line.x1 = 380.0;
                } else {
                    piece.text = (*number).into();
                    (piece.x0, piece.x1) = (20.0, 40.0);
                    line.pieces[0].space_before = true;
                    line.pieces.insert(0, piece);
                    line.x0 = 20.0;
                }
            }
            page
        })
        .collect();
    let blocks = blocks(pages, &[], &[], 10.0);
    let texts = blocks.iter().flat_map(|b| b.lines.iter().map(Line::text));
    texts.collect::<Vec<_>>().join(" ")
}

#[test]
fn only_page_numbers_go_from_the_margin() {
    let pages: [&[&[&str]]; 3] = [
        &[&["[12]"], &[">[13]"], &[], &[], &["[14]", ">[15]"]],
        &[&["12"], &[">13"], &["14"]],
        &[&[">[xi]"], &[">[xii]"]],
    ];
    for pages in pages {
        let text = text_beside_numbers(pages);
        assert!(
            !text.contains(|c: char| c == '[' || c.is_numeric()),
            "{text}"
        );
    }
    let lists: [&[&[&str]]; 5] = [
        &[&["[1]", "[2]", "[3]"], &["[4]", "[5]"]],
        &[&["[12]", "[13]"]],
        &[&["1."], &["2."], &["3."]],
        &[&["(1)", "(2)"], &["(3)"]],
        &[
            &["[1]", "[2]", "[3]", "[4]"],
            &["[5]", "[6]", "[7]", "[8]"],
            &["[9]"],
        ],
    ];
    for pages in lists {
        let text = text_beside_numbers(pages);
        for number in pages.iter().copied().flatten() {
            assert!(text.contains(&format!("{number} text")), "{number}: {text}");
        }
    }
}

#[test]
fn a_compound_that_breaks_at_a_later_hyphen_keeps_it() {
    let dict = Dictionary(vec![HashSet::from(["mother-in-law".to_owned()])]);
    assert_eq!(
        join_hyphen("his mother-in-", "law, came", &dict).as_deref(),
        Some("his mother-in-")
    );
    let dict = Dictionary(vec![["day-to-day", "today"].map(str::to_owned).into()]);
    assert_eq!(
        join_hyphen("his day-to-", "day life", &dict).as_deref(),
        Some("his day-to-")
    );
    for (lines, joined) in [
        (
            ["the state of the art in a state-of-", "the-art house"],
            "the state of the art in a state-of-the-art house",
        ),
        (
            ["a jack-in-the-box is a jack-", "in-the-box always"],
            "a jack-in-the-box is a jack-in-the-box always",
        ),
        // The last part is the first half of a split word.
        (
            ["with confidence and self-confi-", "dence he went"],
            "with confidence and self-confidence he went",
        ),
        (
            ["a man of great self-confi-", "dence he was"],
            "a man of great self-confidence he was",
        ),
        (
            ["today he went day by day, his day-to-", "day to him"],
            "today he went day by day, his day-to-day to him",
        ),
        (
            ["he formed an informed man in a well-in-", "formed way"],
            "he formed an informed man in a well-informed way",
        ),
        // One letter between two hyphens is no half of a split word.
        (
            ["une telle chose, demanda-t-", "elle encore"],
            "une telle chose, demanda-t-elle encore",
        ),
        (["he sat vis-a-", "vis to her"], "he sat vis-a-vis to her"),
        (
            ["il se demanda-", "t-il encore"],
            "il se demanda-t-il encore",
        ),
        // Two hyphens are a dash.
        (
            ["he left with me and came--with-", "out me"],
            "he left with me and came--without me",
        ),
    ] {
        assert_eq!(paragraph(&lines), joined);
    }
}
