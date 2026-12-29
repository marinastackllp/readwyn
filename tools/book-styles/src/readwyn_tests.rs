use ryn_api::{BlockRole, RunStyle, StyledRun};
use ryn_fixtures::BookSpec;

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
    const HEIGHT: u32 = 1_000;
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
            height: HEIGHT,
            cut: false,
            lines: vec![line(0.0, "Chapter One"), line(700.0, "* * *")],
            images: Vec::new(),
            rules: Vec::new(),
            blocks: Vec::new(),
        }],
    };
    let json = serde_json::to_string(&record).expect("a record");
    fs::write(dir.path().join("chapters.json"), json).expect("the record");
    let white = Rgba([255, 255, 255, 255]);
    let mut column = RgbaImage::from_pixel(WIDTH as u32, HEIGHT, white);
    for y in 700..730 {
        for x in 0..WIDTH as u32 {
            column.put_pixel(x, y, Rgba([0, 0, 0, 255]));
        }
    }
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

fn book_with(text: &str, colour: &str) -> Vec<u8> {
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="100"><rect width="100" height="100" fill="{colour}"/></svg>"#
    );
    ryn_fixtures::books::epub(&BookSpec {
        chapters: vec![vec![text.to_owned()]],
        blocks: vec![(0, 0, r#"<img src="../images/a.svg" alt=""/>"#.into())],
        images: vec![("a.svg".into(), svg.into_bytes())],
        css: Some("p { text-align: center }".into()),
        ..BookSpec::new("A Book", "An Author")
    })
}

#[test]
fn a_run_after_a_change_of_the_book_uses_no_file_of_the_earlier_run() {
    let dir = tempfile::tempdir().expect("a folder");
    let (epub, out) = (dir.path().join("book.epub"), dir.path().join("out"));
    let render = |text: &str, colour: &str| {
        fs::write(&epub, book_with(text, colour)).expect("the book");
        render_book(&epub, &out).expect("the book renders");
        let page = fs::read_to_string(out.join("epub/OEBPS/text/chapter1.xhtml"));
        let column = image::open(out.join("000.readwyn.png")).expect("the column");
        let pixels = |colour: [u8; 4]| {
            let column = column.to_rgba8();
            column.pixels().filter(|p| p.0 == colour).count()
        };
        (
            page.expect("the chapter").contains(text),
            pixels([255, 0, 0, 255]) > 1_000,
            pixels([0, 0, 255, 255]) > 1_000,
        )
    };
    assert_eq!(render("The old text.", "#ff0000"), (true, true, false));
    let new = render("The new text.", "#0000ff");
    assert_eq!(new, (true, false, true), "(new text, old red, new blue)");
}

#[test]
fn a_book_with_a_damaged_entry_fails_in_each_run() {
    let dir = tempfile::tempdir().expect("a folder");
    let (epub, out) = (dir.path().join("book.epub"), dir.path().join("out"));
    let mut bytes = book_with("A text.", "#ff0000");
    let name = b"OEBPS/styles/book.css";
    let entry = bytes.windows(name.len()).position(|w| w == name);
    bytes[entry.expect("the entry") + name.len()] = 0xFF;
    fs::write(&epub, bytes).expect("the book");
    let failed = [(); 2].map(|()| render_book(&epub, &out).is_err());
    assert_eq!(failed, [true, true]);
}

#[test]
fn a_book_that_fails_keeps_no_record_of_an_earlier_run() {
    let dir = tempfile::tempdir().expect("a folder");
    let (epub, out) = (dir.path().join("book.epub"), dir.path().join("out"));
    fs::write(&epub, book_with("A text.", "#ff0000")).expect("the book");
    render_book(&epub, &out).expect("the book renders");
    let record = out.join("chapters.json");
    assert!(record.is_file());
    fs::write(&epub, "no ZIP").expect("a file");
    render_book(&epub, &out).expect_err("no book");
    assert!(!record.exists(), "check reads the record");
}
