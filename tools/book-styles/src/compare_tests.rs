use std::path::PathBuf;

use ryn_api::{Inline, RenderBlock, RenderChapter, RunStyle, StyledRun, TextBlock};
use ryn_ui::reader::snapshot::{PaintMeasure, Pictures};

use super::*;
use crate::readwyn::{ColumnLine, FAMILY, render_chapter};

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
