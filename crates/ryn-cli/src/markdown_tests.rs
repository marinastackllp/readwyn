use super::*;
use ryn_api::{ImageBlock, InlinePicture, RunStyle};

fn run(text: &str, bold: bool, italic: bool) -> Inline {
    Inline::Text(StyledRun {
        text: text.to_owned(),
        start: 0,
        style: RunStyle {
            bold,
            italic,
            ..RunStyle::default()
        },
        ..StyledRun::default()
    })
}

fn block(role: BlockRole, inlines: Vec<Inline>) -> RenderBlock {
    RenderBlock::Text(TextBlock {
        role,
        inlines,
        ..TextBlock::default()
    })
}

fn of(blocks: Vec<RenderBlock>) -> RenderChapter {
    RenderChapter {
        blocks,
        ..RenderChapter::default()
    }
}

#[test]
fn a_heading_and_paragraphs_are_markdown_blocks() {
    let chapter = of(vec![
        block(BlockRole::Heading(2), vec![run("Loomings", false, false)]),
        block(
            BlockRole::Paragraph,
            vec![
                run("Call me ", false, false),
                run("Ishmael", false, true),
                run(".", false, false),
            ],
        ),
        block(
            BlockRole::Paragraph,
            vec![
                run("Some ", false, false),
                run("years ", true, false),
                run("ago.", false, false),
            ],
        ),
    ]);
    assert_eq!(
        chapter_text(&chapter, Style::Markdown),
        "## Loomings\n\nCall me *Ishmael*.\n\nSome **years** ago."
    );
    assert_eq!(
        chapter_text(&chapter, Style::Plain),
        "Loomings\n\nCall me Ishmael.\n\nSome years ago."
    );
}

fn chapter_text(chapter: &RenderChapter, style: Style) -> String {
    super::chapter(chapter, style)
}

#[test]
fn a_list_keeps_its_markers_and_a_bullet_becomes_a_dash() {
    let item = |marker: &str, text: &str| {
        RenderBlock::Text(TextBlock {
            role: BlockRole::ListItem,
            marker: Some(marker.to_owned()),
            inlines: vec![run(text, false, false)],
            ..TextBlock::default()
        })
    };
    let chapter = of(vec![item("•", "rope"), item("3.", "anchor")]);
    assert_eq!(
        chapter_text(&chapter, Style::Markdown),
        "- rope\n\n3. anchor"
    );
    assert_eq!(chapter_text(&chapter, Style::Plain), "• rope\n\n3. anchor");
}

#[test]
fn an_empty_block_and_an_image_without_text_leave_nothing() {
    let chapter = of(vec![
        block(BlockRole::Paragraph, vec![run("  ", false, false)]),
        RenderBlock::Image(ImageBlock {
            path: "a.png".into(),
            width: None,
            height: None,
            alt: None,
            offset: 0,
            ..ImageBlock::default()
        }),
        block(BlockRole::Paragraph, vec![run("Text", false, false)]),
    ]);
    assert_eq!(chapter_text(&chapter, Style::Markdown), "Text");
}

#[test]
fn a_picture_in_a_line_gives_its_text_in_the_line() {
    let sign = |alt: &str| {
        Inline::Text(StyledRun {
            picture: Some(Box::new(InlinePicture {
                alt: Some(alt.to_owned()),
                space_after: true,
                ..InlinePicture::default()
            })),
            ..StyledRun::default()
        })
    };
    let line = vec![
        run("Queequeg. his ", false, false),
        sign("cross"),
        run("mark", false, false),
        sign(""),
        run(".", false, false),
    ];
    let chapter = of(vec![block(BlockRole::Paragraph, line)]);
    assert_eq!(
        chapter_text(&chapter, Style::Markdown),
        "Queequeg. his ![cross]() mark."
    );
    assert_eq!(
        chapter_text(&chapter, Style::Plain),
        "Queequeg. his [cross] mark."
    );
}

#[test]
fn a_table_has_a_head_row_in_markdown() {
    let cell = |text: &str| {
        vec![TextBlock {
            inlines: vec![run(text, false, false)],
            ..TextBlock::default()
        }]
    };
    let chapter = of(vec![RenderBlock::Table {
        rows: vec![
            vec![cell("Ship"), cell("Captain")],
            vec![cell("Pequod"), cell("Ahab")],
        ],
        headers: vec![vec![true, true], vec![false, false]],
        style: ryn_api::TableStyle::default(),
    }]);
    assert_eq!(
        chapter_text(&chapter, Style::Markdown),
        "| Ship | Captain |\n| --- | --- |\n| Pequod | Ahab |"
    );
    assert_eq!(
        chapter_text(&chapter, Style::Plain),
        "Ship\tCaptain\nPequod\tAhab"
    );
}

fn cells(texts: &[&str]) -> Vec<Vec<TextBlock>> {
    let cell = |text: &&str| {
        vec![TextBlock {
            inlines: vec![run(text, false, false)],
            ..TextBlock::default()
        }]
    };
    texts.iter().map(cell).collect()
}

#[test]
fn a_cell_of_more_rows_or_columns_keeps_the_next_cells_under_their_heads() {
    let chapter = of(vec![RenderBlock::Table {
        rows: vec![
            cells(&["Region", "Year", "Sales", "Tax"]),
            cells(&["North", "2019", "10", "1"]),
            cells(&["2020", "20", "2"]),
            cells(&["South, all years", "30", "3"]),
        ],
        headers: vec![
            vec![true; 4],
            vec![false; 4],
            vec![false; 3],
            vec![false; 3],
        ],
        style: ryn_api::TableStyle {
            spans: vec![vec![1; 4], vec![1; 4], vec![1; 3], vec![2, 1, 1]],
            row_spans: vec![vec![1; 4], vec![2, 1, 1, 1], vec![1; 3], vec![1; 3]],
            ..ryn_api::TableStyle::default()
        },
    }]);
    assert_eq!(
        chapter_text(&chapter, Style::Markdown),
        "| Region | Year | Sales | Tax |\n\
         | --- | --- | --- | --- |\n\
         | North | 2019 | 10 | 1 |\n\
         |  | 2020 | 20 | 2 |\n\
         | South, all years |  | 30 | 3 |"
    );
    assert_eq!(
        chapter_text(&chapter, Style::Plain),
        "Region\tYear\tSales\tTax\nNorth\t2019\t10\t1\n\t2020\t20\t2\nSouth, all years\t\t30\t3"
    );
}

#[test]
fn a_cell_over_the_whole_table_adds_no_empty_columns() {
    let chapter = of(vec![RenderBlock::Table {
        rows: vec![cells(&["Ships"]), cells(&["Pequod", "Ahab"])],
        headers: Vec::new(),
        style: ryn_api::TableStyle {
            spans: vec![vec![1000], vec![1, 1]],
            ..ryn_api::TableStyle::default()
        },
    }]);
    assert_eq!(
        chapter_text(&chapter, Style::Markdown),
        "|  |  |\n| --- | --- |\n| Ships |  |\n| Pequod | Ahab |"
    );
}

#[test]
fn code_in_a_fence_has_no_marks_of_bold_and_italic() {
    let chapter = of(vec![block(
        BlockRole::Preformatted,
        vec![
            run("def", true, false),
            run(" f(", false, false),
            run("x", false, true),
            run("):", false, false),
        ],
    )]);
    assert_eq!(
        chapter_text(&chapter, Style::Markdown),
        "```\ndef f(x):\n```"
    );
}

#[test]
fn emphasis_goes_inside_the_spaces_of_a_run() {
    let chapter = of(vec![block(
        BlockRole::Paragraph,
        vec![
            run("a", false, false),
            run(" bold ", true, false),
            run("b", false, false),
        ],
    )]);
    assert_eq!(chapter_text(&chapter, Style::Markdown), "a **bold** b");
}
