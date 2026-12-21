use super::*;
use ryn_api::{ImageBlock, RunStyle, StyledRun};

fn run(text: &str, bold: bool, italic: bool) -> Inline {
    Inline::Text(StyledRun {
        text: text.to_owned(),
        start: 0,
        style: RunStyle {
            bold,
            italic,
            ..RunStyle::default()
        },
        link: None,
        lang: None,
        formula: None,
        before: None,
        after: None,
        ruby: None,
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
