use super::*;

#[test]
fn parses_text_cdata_entities_and_attributes() {
    let root = parse(
        r#"<?xml version="1.0"?><a x="1 &amp; 2"><b> one &amp; <![CDATA[<two>]]> &#x0BA4; </b><c/><b>second</b></a>"#,
    )
    .unwrap();
    assert_eq!(root.name, "a");
    assert_eq!(root.attr("x"), Some("1 & 2"));
    assert_eq!(root.text_at("b").as_deref(), Some("one & <two> த"));
    assert_eq!(root.children("b").count(), 2);
    assert_eq!(root.text_at("c"), None);
    assert!(root.find("c").is_some());
}

#[test]
fn an_attribute_value_keeps_its_white_space() {
    // The value is unescaped only: its tabs and line breaks stay, as the parser gave
    // them before quick-xml 0.40, whose `unescape_value` also normalizes them.
    let root = parse("<a x=\"one\ttwo\r\nthree &#x9; four\"/>").unwrap();
    assert_eq!(root.attr("x"), Some("one\ttwo\r\nthree \t four"));
}

#[test]
fn a_document_at_the_depth_limit_parses_and_a_deeper_one_is_an_error() {
    let nested = |depth: usize| format!("{}{}", "<a>".repeat(depth), "</a>".repeat(depth));
    let root = parse(&nested(MAX_DEPTH)).unwrap();
    assert!(root.find("b").is_none());
    assert!(parse(&nested(MAX_DEPTH + 1)).is_err());
    // Open elements that never close are an error too, also past the limit.
    assert!(parse(&"<a>".repeat(MAX_DEPTH * 4)).is_err());
}

#[test]
fn a_document_with_too_many_elements_and_attributes_is_an_error() {
    let flat = |attrs: &str, n: usize| format!("<a{attrs}>{}</a>", "<b/>".repeat(n));
    assert_eq!(
        parse(&flat("", MAX_NODES - 1)).unwrap().children.len(),
        MAX_NODES - 1
    );
    assert!(parse(&flat("", MAX_NODES)).is_err());
    // An attribute counts as much as an element.
    assert_eq!(
        parse(&flat(r#" x="1""#, MAX_NODES - 2)).unwrap().attr("x"),
        Some("1")
    );
    assert!(parse(&flat(r#" x="1" y="2""#, MAX_NODES - 2)).is_err());
}

#[test]
fn an_element_with_too_many_attributes_is_an_error() {
    let tag = |n: usize, end: &str| {
        let attrs: String = (0..n).map(|i| format!(" a{i}=\"{i}\"")).collect();
        format!("<a{attrs}{end}")
    };
    for end in ["></a>", "/>"] {
        let root = parse(&tag(MAX_ATTRIBUTES, end)).unwrap();
        assert_eq!(root.attrs.len(), MAX_ATTRIBUTES);
        let last = MAX_ATTRIBUTES - 1;
        assert_eq!(
            root.attr(&format!("a{last}")),
            Some(last.to_string().as_str())
        );
        assert!(parse(&tag(MAX_ATTRIBUTES + 1, end)).is_err());
    }
    // A huge tag fails at the limit, before its later attributes are read.
    assert!(parse(&tag(200_000, "/>")).is_err());
}

#[test]
fn rejects_broken_xml() {
    assert!(parse("<a><b></a>").is_err());
    assert!(parse("").is_err());
}
