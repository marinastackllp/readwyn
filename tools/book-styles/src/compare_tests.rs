use std::path::PathBuf;

use ryn_api::{Inline, RenderBlock, RenderChapter, RunStyle, StyledRun, TableStyle, TextBlock};
use ryn_ui::reader::snapshot::{PaintMeasure, Pictures};

use super::*;
use crate::readwyn::{ColumnLine, FAMILY, block_records, render_chapter};

fn element(tag: &str) -> Element {
    Element {
        i: 1,
        tag: tag.into(),
        shown: true,
        display: "block".into(),
        align: "start".into(),
        caps: "normal".into(),
        transform: "none".into(),
        float: "none".into(),
        space: "normal".into(),
        ..Element::default()
    }
}

#[test]
fn the_key_of_a_text_keeps_its_letters_in_lower_case() {
    assert_eq!(key("Small Caps, and a hy-\nphen!"), "smallcapsandahyphen");
}

#[test]
fn the_column_finds_a_text_across_its_lines() {
    let line = |y: f32, text: &str| ColumnLine {
        y,
        height: 30.0,
        x: 0.0,
        text: text.into(),
    };
    let chapter = ChapterRecord {
        index: 0,
        path: String::new(),
        xhtml_in_manifest: true,
        height: 100,
        cut: false,
        lines: vec![
            line(0.0, "Chapter One"),
            line(30.0, "It was a dark and storm"),
            line(60.0, "y night; the rain fell."),
        ],
        images: Vec::new(),
        rules: Vec::new(),
        blocks: Vec::new(),
    };
    let column = Column::new(&chapter);
    let (line, _) = column
        .find("It was a dark and stormy night", 0)
        .expect("found");
    assert_eq!(line, 1);
    assert_eq!(column.find("Not in the chapter at all", 0), None);
}

#[test]
fn a_poem_line_shown_as_a_block_is_a_styled_element() {
    let mut span = element("span");
    span.indent = -19.0;
    span.pl = 19.0;
    let parent = element("p");
    assert_eq!(
        reasons(&span, Some(&parent)),
        ["display: block", "hanging indent", "side margins"]
    );
    assert!(reasons(&parent, None).is_empty());
}

#[test]
fn a_centred_element_inside_a_centred_element_is_not_styled_again() {
    let mut outer = element("div");
    outer.align = "center".into();
    let mut inner = element("p");
    inner.align = "center".into();
    assert_eq!(reasons(&outer, None), ["text-align: center"]);
    assert!(reasons(&inner, Some(&outer)).is_empty());
}

#[test]
fn the_signature_names_the_classes_in_order_and_the_type() {
    let mut e = element("p");
    e.cls = "b a".into();
    e.ty = "z3998:signature".into();
    assert_eq!(signature(&e), "p.a.b[z3998:signature]");
}

fn text_block(text: &str) -> TextBlock {
    TextBlock {
        scale: 1.0,
        inlines: vec![Inline::Text(StyledRun {
            text: text.into(),
            style: RunStyle {
                scale: 1.0,
                ..RunStyle::default()
            },
            ..StyledRun::default()
        })],
        ..TextBlock::default()
    }
}

const PAGE_HEIGHT: u32 = 4_000;

fn book(name: &str, pages: Vec<Vec<Element>>) -> PathBuf {
    let out = std::env::temp_dir().join(format!("book-styles-{name}-{}", std::process::id()));
    fs::create_dir_all(&out).expect("a folder");
    let measure = PaintMeasure::new(FAMILY);
    let mut book = BookRecord {
        chapters: Vec::new(),
    };
    for (index, elements) in pages.into_iter().enumerate() {
        let chapter = RenderChapter {
            index: index as u32,
            blocks: vec![RenderBlock::Text(text_block("The text of the chapter."))],
            ..RenderChapter::default()
        };
        let (column, record) = render_chapter(&chapter, &measure, &Pictures::default());
        book.chapters.push(record);
        let file = |end: &str| out.join(format!("{}.{end}", chapter_name(index)));
        column.save(file("readwyn.png")).expect("a picture");
        RgbaImage::new(WIDTH as u32, PAGE_HEIGHT)
            .save(file("browser.png"))
            .expect("a picture");
        let page = Page {
            height: PAGE_HEIGHT as f32,
            elements,
        };
        let page = serde_json::to_string(&page).expect("a record");
        fs::write(file("browser.json"), page).expect("a file");
    }
    let book = serde_json::to_string(&book).expect("a record");
    fs::write(out.join("chapters.json"), book).expect("a file");
    out
}

#[test]
fn a_book_with_a_chapter_without_browser_output_is_an_error_and_keeps_its_review() {
    let out = book("missing", vec![Vec::new(), Vec::new(), Vec::new()]);
    let review = out.join("review/index.md");
    fs::create_dir_all(out.join("review")).expect("a folder");
    fs::write(&review, "an earlier review").expect("a file");
    fs::remove_file(out.join("001.browser.json")).expect("a file");
    fs::remove_file(out.join("002.browser.png")).expect("a file");
    let result = compare_book(&out);
    let kept = fs::read_to_string(&review);
    fs::remove_dir_all(&out).ok();
    let error = result.expect_err("two chapters have no output of the browser");
    assert!(error.contains("001, 002"), "{error}");
    assert!(!error.contains("000"), "{error}");
    assert_eq!(kept.expect("the review"), "an earlier review");
}

fn styled(class: &str, y: f32) -> Element {
    Element {
        cls: class.into(),
        space: "pre".into(),
        y,
        h: 30.0,
        ..element("p")
    }
}

fn crops_of(name: &str, pages: Vec<Vec<Element>>) -> Vec<(Crop, u32)> {
    let out = book(name, pages);
    compare_book(&out).expect("a review");
    let review = out.join("review");
    let index = fs::read_to_string(review.join("index.json")).expect("the index");
    let crops: Vec<Crop> = serde_json::from_str(&index).expect("the crops");
    let crops = crops
        .into_iter()
        .map(|crop| {
            let (_, height) = image::image_dimensions(review.join(&crop.file)).expect("a crop");
            (crop, height)
        })
        .collect();
    fs::remove_dir_all(&out).ok();
    crops
}

#[test]
fn an_element_below_the_end_of_the_image_is_no_example_of_its_style() {
    let end = PAGE_HEIGHT as f32;
    let crops = crops_of(
        "below",
        vec![
            vec![styled("verse", end), styled("verse", end + 1_000.0)],
            vec![styled("verse", 300.0)],
        ],
    );
    let places: Vec<_> = crops
        .iter()
        .map(|(c, _)| (c.chapter, c.elements.len()))
        .collect();
    assert_eq!(places, [(1, 1)]);
    assert!(crops[0].1 > 100, "{} px high", crops[0].1);
}

#[test]
fn an_element_without_a_crop_is_no_example_of_its_style() {
    let mut first: Vec<Element> = (0..6)
        .map(|n| styled(&format!("c{n}"), 400.0 * n as f32))
        .collect();
    first.extend([styled("verse", 2_400.0), styled("verse", 2_800.0)]);
    let crops = crops_of("dropped", vec![first, vec![styled("verse", 300.0)]]);
    let chapters: Vec<_> = crops.iter().map(|(c, _)| c.chapter).collect();
    assert_eq!(chapters, [0, 0, 0, 0, 0, 0, 1]);
    assert_eq!(crops[6].0.elements[0].signature, "p.verse");
}

#[test]
fn a_text_that_the_html_centres_is_a_styled_element() {
    let mut center = element("center");
    center.align = "-webkit-center".into();
    let mut right = element("p");
    right.align = "-webkit-right".into();
    let body = element("div");
    assert_eq!(reasons(&center, Some(&body)), ["text-align: center"]);
    assert_eq!(reasons(&right, Some(&body)), ["text-align: right"]);
    let mut inner = element("p");
    inner.align = "center".into();
    assert!(reasons(&inner, Some(&center)).is_empty());
}

#[test]
fn a_short_heading_gives_its_own_block() {
    let night = "It was a dark night and the rain fell.";
    let text = |t: &str| RenderBlock::Text(text_block(t));
    let table = RenderBlock::Table {
        rows: vec![vec![
            vec![text_block("Wheat")],
            vec![text_block("Shillings")],
        ]],
        headers: Vec::new(),
        style: TableStyle::default(),
    };
    let chapter = RenderChapter {
        blocks: vec![
            text("II"),
            text("III"),
            text("II"),
            text(night),
            text("Prices"),
            table,
            text("End"),
        ],
        ..RenderChapter::default()
    };
    let blocks = block_records(&chapter);
    let place = |text: &str| {
        let block = block_for(&blocks, text)?;
        blocks.iter().position(|b| std::ptr::eq(b, block))
    };
    assert_eq!(place(&format!("II {night}")), Some(2));
    assert_eq!(place("Prices Wheat Shillings End"), Some(4));
    assert_eq!(place("End"), Some(8));
    assert_eq!(place("II The next day was bright and dry."), None);
    assert_eq!(place("En"), None);
}
