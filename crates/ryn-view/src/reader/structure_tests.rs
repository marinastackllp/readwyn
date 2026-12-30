use super::*;
use crate::reader::layout::tests::{FakeMeasure, paragraph, run};
use crate::reader::layout::{LayoutConfig, paginate};
use ryn_api::{Formula, ImageBlock, InlinePicture, ListPlace, StyledRun, TextAlignment};

fn config(height: f32) -> LayoutConfig {
    LayoutConfig {
        width: 100.0,
        height,
        font_size: 10.0,
        line_spacing: 1.5,
        hyphenate: false,
        scroll: false,
    }
}

fn heading(text: &str, start: u32, level: u8) -> RenderBlock {
    RenderBlock::Text(TextBlock {
        role: BlockRole::Heading(level),
        ..paragraph(text, start)
    })
}

fn item(text: &str, start: u32, item: u32, items: u32, ordered: bool) -> RenderBlock {
    RenderBlock::Text(TextBlock {
        role: BlockRole::ListItem,
        lists: vec![ListPlace {
            list: 0,
            item,
            items,
            ordered,
        }],
        ..paragraph(text, start)
    })
}

fn french(text: &str, start: u32) -> RenderBlock {
    let Inline::Text(run) = run(text, start) else {
        unreachable!("`run` makes a text run");
    };
    RenderBlock::Text(TextBlock {
        inlines: vec![Inline::Text(StyledRun {
            lang: Some("fr".to_owned()),
            ..run
        })],
        ..paragraph("", start)
    })
}

fn image(offset: u32, alt: Option<&str>) -> RenderBlock {
    RenderBlock::Image(ImageBlock {
        path: "i.jpg".into(),
        width: Some(40),
        height: Some(20),
        alt: alt.map(str::to_owned),
        offset,
        ..ImageBlock::default()
    })
}

fn chapter(blocks: Vec<RenderBlock>) -> RenderChapter {
    RenderChapter {
        lang: Some("en".to_owned()),
        length: 1000,
        blocks,
        ..RenderChapter::default()
    }
}

fn parts(chapter: &RenderChapter, height: f32) -> Vec<Vec<String>> {
    let layout = paginate(chapter, &config(height), &FakeMeasure);
    layout
        .pages
        .iter()
        .map(|page| {
            page_parts(chapter, page, Some("en-GB"), &|_| true)
                .into_iter()
                .map(|part| match part {
                    PagePart::Open(role) => format!("{role:?}"),
                    PagePart::Close => "Close".to_owned(),
                    PagePart::Line(i) => line_text(&page.lines[i]),
                    PagePart::Image { label, .. } => format!("Image {label:?}"),
                })
                .collect()
        })
        .collect()
}

#[test]
fn a_page_gives_its_headings_lists_images_and_languages() {
    let chapter = chapter(vec![
        heading("The Lamp", 0, 1),
        RenderBlock::Text(paragraph("Plain text.", 9)),
        image(21, Some("A lens")),
        image(22, Some("")),
        item("Cloth", 23, 1, 2, false),
        item("Brush", 29, 2, 2, false),
        french("Merci bien.", 35),
    ]);
    let pages = parts(&chapter, 1000.0);
    assert_eq!(
        pages,
        vec![vec![
            "Heading { level: 1, label: \"The Lamp\" }",
            "The Lamp",
            "Close",
            "Plain text.",
            "Image Some(\"A lens\")",
            "List { items: 2, ordered: false }",
            "ListItem { item: 1, items: 2 }",
            "Cloth",
            "Close",
            "ListItem { item: 2, items: 2 }",
            "Brush",
            "Close",
            "Close",
            "Language(\"fr\")",
            "Merci bien.",
            "Close",
        ]]
    );
}

#[test]
fn a_table_gives_its_rows_and_cells() {
    let cell = |text: &str, start: u32| vec![paragraph(text, start)];
    let chapter = chapter(vec![RenderBlock::Table {
        rows: vec![
            vec![cell("Day", 0), cell("High", 4)],
            vec![cell("Monday", 9), cell("06:12", 16)],
        ],
        headers: vec![vec![true, true], vec![false, false]],
        style: ryn_api::TableStyle::default(),
    }]);
    let pages = parts(&chapter, 1000.0);
    assert_eq!(
        pages,
        vec![vec![
            "Table { rows: 2, columns: 2 }",
            "Row { row: 0 }",
            "Cell { row: 0, column: 0, header: Some(Column) }",
            "Day",
            "Close",
            "Cell { row: 0, column: 1, header: Some(Column) }",
            "High",
            "Close",
            "Close",
            "Row { row: 1 }",
            "Cell { row: 1, column: 0, header: None }",
            "Monday",
            "Close",
            "Cell { row: 1, column: 1, header: None }",
            "06:12",
            "Close",
            "Close",
            "Close",
        ]]
    );
}

#[test]
fn a_heading_split_over_two_pages_is_a_heading_on_each_page() {
    let chapter = chapter(vec![heading(
        "One two three four five six seven eight nine ten eleven twelve",
        0,
        2,
    )]);
    let pages = parts(&chapter, 30.0);
    assert!(pages.len() >= 2, "{pages:?}");
    for page in &pages {
        assert!(
            page[0].starts_with("Heading { level: 2, label: \""),
            "{page:?}"
        );
        assert_eq!(page.last().map(String::as_str), Some("Close"));
    }
    assert_eq!(
        pages[0][0],
        "Heading { level: 2, label: \"One two three four five six seven eight\" }"
    );
}

#[test]
fn the_name_of_a_heading_has_no_hyphen_of_the_layout() {
    let text = "The Reconstruction of a Well-known International Bridge";
    let chapter = chapter(vec![heading(text, 0, 1)]);
    let hyphenated = LayoutConfig {
        hyphenate: true,
        ..config(1000.0)
    };
    let layout = paginate(&chapter, &hyphenated, &FakeMeasure);
    let page = &layout.pages[0];
    assert!(
        page.lines.iter().any(|line| line.hyphen.is_some()),
        "precondition: a word breaks with a hyphen: {:?}",
        page.lines
    );
    let parts = page_parts(&chapter, page, Some("en"), &|_| true);
    assert_eq!(
        parts[0],
        PagePart::Open(PartRole::Heading {
            level: 1,
            label: text.to_owned(),
        })
    );
}

#[test]
fn the_name_of_a_heading_has_only_the_spaces_of_the_book() {
    let title = "第一章 东方的故事讲述者在黎明之前离开了城市";
    let broken = RenderBlock::Text(TextBlock {
        role: BlockRole::Heading(2),
        inlines: vec![run("东方的故事", 100), Inline::LineBreak, run("城市", 106)],
        ..paragraph("", 100)
    });
    let dash = "The Harbour, Quays - A Tale";
    for align in [TextAlignment::Start, TextAlignment::Justify] {
        let wrapped = RenderBlock::Text(TextBlock {
            role: BlockRole::Heading(1),
            align,
            ..paragraph(title, 0)
        });
        let chapter = chapter(vec![wrapped, broken.clone(), heading(dash, 200, 2)]);
        let layout = paginate(&chapter, &config(1000.0), &FakeMeasure);
        let page = &layout.pages[0];
        assert_eq!(page.lines.len(), 6, "precondition: each heading wraps");
        let labels: Vec<String> = page_parts(&chapter, page, Some("en"), &|_| true)
            .into_iter()
            .filter_map(|part| match part {
                PagePart::Open(PartRole::Heading { label, .. }) => Some(label),
                _ => None,
            })
            .collect();
        assert_eq!(labels, [title, "东方的故事 城市", dash], "{align:?}");
    }
}

#[test]
fn the_text_of_a_style_sheet_parts_two_words_of_a_heading_and_a_reading_does_not() {
    let name = |first: StyledRun, second: &str| {
        let next = first.start + first.text.chars().count() as u32;
        let chapter = chapter(vec![RenderBlock::Text(TextBlock {
            role: BlockRole::Heading(1),
            inlines: vec![Inline::Text(first), run(second, next)],
            ..paragraph("", 0)
        })]);
        let layout = paginate(&chapter, &config(1000.0), &FakeMeasure);
        let page = &layout.pages[0];
        let label = page_parts(&chapter, page, Some("en"), &|_| true)
            .into_iter()
            .find_map(|part| match part {
                PagePart::Open(PartRole::Heading { label, .. }) => Some(label),
                _ => None,
            });
        (label.unwrap_or_default(), page.lines.len())
    };
    let first = |text: &str| match run(text, 0) {
        Inline::Text(run) => run,
        Inline::LineBreak => unreachable!("`run` makes a text run"),
    };
    let long = "P".repeat(18);
    // The long text and ": " fill the first line.
    for (text, after, lines) in [("Part1", ": ", 1), ("Part1", " ", 1), (&long, ": ", 2)] {
        let part = StyledRun {
            after: Some(after.to_owned()),
            ..first(text)
        };
        assert_eq!(name(part, "Loom"), (format!("{text} Loom"), lines));
    }
    let read = StyledRun {
        ruby: Some("とうきょう".to_owned()),
        ..first("東京")
    };
    assert_eq!(name(read, "駅"), ("東京駅".to_owned(), 1));
}

fn image_labels(chapter: &RenderChapter, height: f32) -> Vec<Vec<String>> {
    let mut pages = parts(chapter, height);
    for page in &mut pages {
        page.retain(|part| part.starts_with("Image"));
    }
    pages
}

#[test]
fn two_pictures_in_a_row_each_give_their_own_description() {
    let plates = |first: Option<&str>, second: Option<&str>| {
        chapter(vec![
            RenderBlock::Text(paragraph("Before", 0)),
            image(7, first),
            image(7, second),
            RenderBlock::Text(paragraph("After", 7)),
        ])
    };
    let map = "Image Some(\"A map\")";
    let lighthouse = "Image Some(\"A lighthouse\")";
    let both = plates(Some("A map"), Some("A lighthouse"));
    assert_eq!(image_labels(&both, 1000.0), [[map, lighthouse]]);
    let pages: Vec<Vec<String>> = image_labels(&both, 30.0)
        .into_iter()
        .filter(|page| !page.is_empty())
        .collect();
    assert_eq!(pages, [[map], [lighthouse]]);
    let after_ornament = plates(Some(""), Some("A lighthouse"));
    assert_eq!(image_labels(&after_ornament, 1000.0), [[lighthouse]]);
    let before_ornament = plates(Some("A map"), Some(""));
    assert_eq!(image_labels(&before_ornament, 1000.0), [[map]]);
    let after_undescribed = plates(None, Some("A lighthouse"));
    assert_eq!(
        image_labels(&after_undescribed, 1000.0),
        [["Image None", lighthouse]]
    );
}

fn table(rows: &[&[(&str, bool)]], style: ryn_api::TableStyle) -> RenderChapter {
    let mut start = 0;
    let mut place = |text: &str| {
        let block = paragraph(text, start);
        start += text.chars().count() as u32 + 1;
        vec![block]
    };
    chapter(vec![RenderBlock::Table {
        rows: rows
            .iter()
            .map(|row| row.iter().map(|(text, _)| place(text)).collect())
            .collect(),
        headers: rows
            .iter()
            .map(|row| row.iter().map(|(_, header)| *header).collect())
            .collect(),
        style,
    }])
}

fn place_of(chapter: &RenderChapter, text: &str) -> (u32, u32, Option<String>) {
    let offset = chapter
        .blocks
        .iter()
        .flat_map(text_blocks)
        .find(|block| cell_text(std::slice::from_ref(*block)) == text)
        .and_then(TextBlock::start)
        .expect("the text is in a cell");
    let cell = cell_at(chapter, offset).expect("the offset is in a cell");
    (cell.row, cell.column, cell.header)
}

#[test]
fn the_header_of_a_row_is_not_the_header_of_a_column() {
    let tides = |corner: (&'static str, bool)| {
        table(
            &[
                &[corner, ("High", true)],
                &[("Monday", true), ("06:12", false)],
                &[("Tuesday", true), ("06:58", false)],
            ],
            ryn_api::TableStyle::default(),
        )
    };
    let no_corner = tides(("", false));
    assert_eq!(place_of(&no_corner, "Tuesday"), (2, 0, None));
    assert_eq!(place_of(&no_corner, "06:58"), (2, 1, Some("High".into())));
    let corner = tides(("Day", true));
    assert_eq!(place_of(&corner, "Day"), (0, 0, None));
    assert_eq!(place_of(&corner, "Tuesday"), (2, 0, Some("Day".into())));

    let facts = table(
        &[
            &[("Name", true), ("Ann", false)],
            &[("Age", true), ("30", false)],
        ],
        ryn_api::TableStyle::default(),
    );
    assert_eq!(place_of(&facts, "Age"), (1, 0, None));
    assert_eq!(place_of(&facts, "30"), (1, 1, None));

    let roles = |chapter: &RenderChapter| -> Vec<String> {
        let page = parts(chapter, 1000.0).remove(0);
        page.iter()
            .filter_map(|part| Some(part.split_once("header: ")?.1.to_owned()))
            .collect()
    };
    let [heads_column, heads_row, data] = ["Some(Column) }", "Some(Row) }", "None }"];
    assert_eq!(roles(&facts), [heads_row, data, heads_row, data]);
    let totals = table(
        &[
            &[("Monday", true), ("1", false)],
            &[("Tuesday", true), ("2", false)],
            &[("Total", true), ("3", true)],
        ],
        ryn_api::TableStyle::default(),
    );
    assert_eq!(roles(&totals)[..4], [heads_row, data, heads_row, data]);
    let titled_facts = table(
        &[&[("Facts", true)], &[("Name", true), ("Ann", false)]],
        ryn_api::TableStyle::default(),
    );
    assert_eq!(roles(&titled_facts), [heads_column, heads_row, data]);

    for title_is_header in [false, true] {
        let titled = table(
            &[
                &[("Table 4", title_is_header)],
                &[("Name", true), ("Score", true)],
                &[("Ann", true), ("7", false)],
            ],
            ryn_api::TableStyle::default(),
        );
        assert_eq!(place_of(&titled, "Ann"), (2, 0, Some("Name".into())));
        assert_eq!(place_of(&titled, "7"), (2, 1, Some("Score".into())));
        let title = if title_is_header { heads_column } else { data };
        assert_eq!(
            roles(&titled),
            [title, heads_column, heads_column, heads_row, data]
        );
    }
}

#[test]
fn a_cell_after_a_wide_or_a_tall_cell_gives_the_column_that_the_page_shows() {
    let wide = table(
        &[
            &[("Name", true), ("Score", true), ("Rank", true)],
            &[("Ann", false), ("7", false), ("9", false), ("1", false)],
        ],
        ryn_api::TableStyle {
            spans: vec![vec![1, 2, 1], vec![1, 1, 1, 1]],
            ..ryn_api::TableStyle::default()
        },
    );
    assert_eq!(place_of(&wide, "7"), (1, 1, Some("Score".into())));
    assert_eq!(place_of(&wide, "9"), (1, 2, Some("Score".into())));
    assert_eq!(place_of(&wide, "1"), (1, 3, Some("Rank".into())));
    assert_eq!(place_of(&wide, "Rank"), (0, 3, None));

    let tall = table(
        &[
            &[("Day", true), ("Tide", true), ("Time", true)],
            &[("Monday", false), ("High", false), ("06:12", false)],
            &[("Low", false), ("12:20", false)],
        ],
        ryn_api::TableStyle {
            row_spans: vec![vec![1, 1, 1], vec![2, 1, 1], vec![1, 1]],
            ..ryn_api::TableStyle::default()
        },
    );
    assert_eq!(place_of(&tall, "Low"), (2, 1, Some("Tide".into())));
    assert_eq!(place_of(&tall, "12:20"), (2, 2, Some("Time".into())));

    let page = parts(&wide, 1000.0).remove(0);
    assert_eq!(page[0], "Table { rows: 2, columns: 4 }");
    let columns: Vec<&str> = page
        .iter()
        .filter_map(|part| part.strip_prefix("Cell { row: ")?.split(", ").nth(1))
        .collect();
    let shown = [0, 1, 3, 0, 1, 2, 3].map(|column| format!("column: {column}"));
    assert_eq!(columns, shown);

    let titled = table(
        &[&[("Table 4", false)], &[("Ann", false), ("7", false)]],
        ryn_api::TableStyle {
            spans: vec![vec![100], vec![1, 1]],
            ..ryn_api::TableStyle::default()
        },
    );
    let page = parts(&titled, 1000.0).remove(0);
    assert_eq!(page[0], "Table { rows: 2, columns: 2 }");
}

#[test]
fn only_the_visible_lines_are_parts() {
    let chapter = chapter(vec![
        heading("Title", 0, 1),
        RenderBlock::Text(paragraph("Body", 6)),
    ]);
    let layout = paginate(&chapter, &config(1000.0), &FakeMeasure);
    let page = &layout.pages[0];
    let parts = page_parts(&chapter, page, Some("en"), &|i| i == 1);
    assert_eq!(parts, [PagePart::Line(1)]);
}

#[test]
fn a_page_has_the_language_of_its_chapter_else_of_the_book() {
    let mut chapter = chapter(vec![RenderBlock::Text(paragraph("Bonjour", 0))]);
    chapter.lang = Some("fr".to_owned());
    let layout = paginate(&chapter, &config(1000.0), &FakeMeasure);
    let page = &layout.pages[0];
    assert_eq!(page_language(&chapter, Some("en")), Some("fr".to_owned()));
    assert_eq!(
        page_parts(&chapter, page, Some("en"), &|_| true),
        [PagePart::Line(0)]
    );
    chapter.lang = None;
    assert_eq!(page_language(&chapter, Some("en")), Some("en".to_owned()));
}

#[test]
fn a_formula_gives_its_description_else_the_words_and_the_parts_of_its_structure() {
    let mut chapter = chapter(vec![RenderBlock::Text(paragraph("Let x2 be y+1 or z.", 0))]);
    let fraction = "<math display=\"block\"><mfrac><mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow>\
                    <mn>2</mn></mfrac></math>";
    chapter.formulas = vec![
        Formula {
            start: 4,
            end: 6,
            mathml: "<math><msup><mi>x</mi><mn>2</mn></msup></math>".to_owned(),
            description: Some("x squared".to_owned()),
            block: true,
        },
        Formula {
            start: 10,
            end: 13,
            mathml: "<math><mi>y</mi><mo>+</mo><mn>1</mn></math>".to_owned(),
            description: None,
            block: false,
        },
        Formula {
            start: 14,
            end: 16,
            mathml: fraction.to_owned(),
            description: None,
            block: true,
        },
        Formula {
            start: 17,
            end: 18,
            description: None,
            ..Formula::default()
        },
    ];
    let layout = paginate(&chapter, &config(1000.0), &FakeMeasure);
    let spoken = spoken_formulas(&chapter, &layout.pages[0]);
    let words: Vec<(Range<u32>, &str)> = spoken
        .iter()
        .map(|f| (f.range.clone(), f.words.as_str()))
        .collect();
    assert_eq!(
        words,
        [
            (4..6, "x squared"),
            (10..13, "y plus 1"),
            (14..16, "the fraction a plus b, over 2, end fraction")
        ]
    );
    let parts = spoken[0].parts.as_ref().expect("the parts");
    assert_eq!(parts.words, "x squared");
    assert!(parts.children.is_empty(), "{:?}", parts.children);
    assert_eq!(spoken[1].parts, None);
    let parts = spoken[2].parts.as_ref().expect("the parts");
    let slots: Vec<(ryn_api::math::Role, &str, usize)> = parts
        .children
        .iter()
        .map(|p| (p.role, p.words.as_str(), p.children.len()))
        .collect();
    assert_eq!(
        slots,
        [
            (ryn_api::math::Role::Numerator, "a plus b", 0),
            (ryn_api::math::Role::Denominator, "2", 0)
        ]
    );
}

#[test]
fn the_block_around_an_offset_is_its_paragraph() {
    let chapter = chapter(vec![
        RenderBlock::Text(paragraph("First paragraph.", 0)),
        RenderBlock::Text(paragraph("Second paragraph here.", 17)),
    ]);
    assert_eq!(block_around(&chapter, 3), Some(0..16));
    assert_eq!(block_around(&chapter, 17), Some(17..39));
    assert_eq!(block_around(&chapter, 38), Some(17..39));
    assert_eq!(block_around(&chapter, 500), None);
}

#[test]
fn a_picture_in_a_line_is_read_after_its_line_inside_its_paragraph() {
    let RenderBlock::Text(mut block) = item("his ", 0, 1, 1, false) else {
        unreachable!("`item` makes a text block");
    };
    block.inlines.push(Inline::Text(StyledRun {
        start: 4,
        picture: Some(Box::new(InlinePicture {
            path: "cross.png".into(),
            width: 1.0,
            height: 1.0,
            alt: Some("a cross".to_owned()),
            ..InlinePicture::default()
        })),
        ..StyledRun::default()
    }));
    block.inlines.push(run(" mark.", 4));
    let plain = paragraph("his mark.", 20);
    let chapter = chapter(vec![RenderBlock::Text(block), RenderBlock::Text(plain)]);
    assert_eq!(
        parts(&chapter, 200.0),
        [[
            "List { items: 1, ordered: false }",
            "ListItem { item: 1, items: 1 }",
            "his mark.",
            "Image Some(\"a cross\")",
            "Close",
            "Close",
            "his mark.",
        ]]
    );
}

#[test]
fn a_selection_keeps_a_space_inside_a_text_and_none_at_its_end() {
    let mut verse = paragraph("One", 0);
    verse.inlines.push(Inline::LineBreak);
    verse.inlines.push(run("\u{a0}two\u{a0}x\u{a0}", 3));
    let blocks = [verse, paragraph("\u{a0}", 9), paragraph("Next", 10)];
    let chapter = RenderChapter {
        length: 14,
        ..chapter(blocks.map(RenderBlock::Text).to_vec())
    };
    let texts = ChapterTexts::new(&chapter);
    for (range, text) in [
        (0..4, Some(0..4)),
        (3..5, Some(3..5)),
        (4..8, Some(4..8)),
        (3..10, Some(3..9)),
        (1..1, None),
        (9..12, Some(10..12)),
        (9..10, None),
        (7..8, None),
        (14..15, None),
    ] {
        assert_eq!(texts.text_within(range.clone()), text, "{range:?}");
    }
}

#[test]
fn a_selection_ends_before_an_offset_that_the_end_and_an_indent_have() {
    let blocks = [paragraph("One\u{a0}", 0), paragraph("\u{a0}Next", 3)];
    let texts = ChapterTexts::new(&chapter(blocks.map(RenderBlock::Text).to_vec()));
    assert_eq!(texts.text_within(0..4), Some(0..3));
    assert_eq!(texts.text_within(3..5), Some(3..5));
    assert_eq!(texts.words_in_text(0..8, &(3..4)), 0..4, "a press");
    assert_eq!(texts.words_in_text(0..8, &(3..5)), 3..8, "a drag");
}
