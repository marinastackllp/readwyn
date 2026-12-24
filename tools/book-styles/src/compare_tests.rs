use super::*;
use crate::readwyn::ColumnLine;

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
