use ryn_api::{BlockRole, RunStyle, StyledRun};

use super::*;

fn paragraph(text: &str, start: u32, align: TextAlignment) -> RenderBlock {
    RenderBlock::Text(TextBlock {
        role: BlockRole::Paragraph,
        align,
        scale: 1.0,
        inlines: vec![Inline::Text(StyledRun {
            text: text.into(),
            start,
            style: RunStyle {
                scale: 1.0,
                ..RunStyle::default()
            },
            ..StyledRun::default()
        })],
        ..TextBlock::default()
    })
}

#[test]
fn a_chapter_is_one_column_of_the_width_of_the_view_scroll() {
    let chapter = RenderChapter {
        blocks: vec![
            paragraph("The first line.", 0, TextAlignment::Start),
            paragraph("A centred line.", 16, TextAlignment::Center),
        ],
        length: 31,
        ..RenderChapter::default()
    };
    let measure = Spaced::new(PaintMeasure::new(FAMILY), Spacing::NONE);
    let (column, record) = render_chapter(&chapter, &measure, &Pictures::default());
    assert_eq!(column.width(), WIDTH as u32);
    assert_eq!(column.height(), record.height);
    let texts: Vec<&str> = record.lines.iter().map(|l| l.text.as_str()).collect();
    assert_eq!(texts, ["The first line.", "A centred line."]);
    assert!(
        record.lines[1].x > 100.0,
        "the centred line is in the middle"
    );
    assert_eq!(record.blocks[1].align, "center");
    let ink = column.pixels().filter(|p| p.0[0] < 128).count();
    assert!(ink > 100, "the text is painted: {ink} dark pixels");
}
