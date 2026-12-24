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

#[test]
fn a_crop_of_a_text_without_letters_is_the_place_of_that_text() {
    let dir = tempfile::tempdir().expect("a folder");
    let line = |y: f32, text: &str| ColumnLine {
        y,
        height: 30.0,
        x: 0.0,
        text: text.into(),
    };
    let record = BookRecord {
        chapters: vec![ChapterRecord {
            index: 0,
            path: String::new(),
            xhtml_in_manifest: false,
            height: 3_000,
            cut: false,
            lines: vec![line(0.0, "Chapter One"), line(2_000.0, "* * *")],
            images: Vec::new(),
            rules: Vec::new(),
            blocks: Vec::new(),
        }],
    };
    let json = serde_json::to_string(&record).expect("a record");
    fs::write(dir.path().join("chapters.json"), json).expect("the record");
    let column = RgbaImage::from_fn(WIDTH as u32, 3_000, |_, y| {
        let ink = if (2_000..2_030).contains(&y) { 0 } else { 255 };
        Rgba([ink, ink, ink, 255])
    });
    column
        .save(dir.path().join("000.readwyn.png"))
        .expect("the picture");

    for text in ["* * *", "***"] {
        let path = crop(dir.path(), "000", text).expect("the line of the sign");
        let part = image::open(path).expect("the crop").to_luma8();
        let ink = part.pixels().filter(|p| p.0[0] == 0).count();
        assert_eq!(ink, 30 * WIDTH as usize, "{text}");
    }
    for text in ["\u{2042}", " "] {
        let error = crop(dir.path(), "000", text).expect_err("no such line");
        assert_eq!(error, format!("no line with {text:?} in chapter 000"));
    }
}
