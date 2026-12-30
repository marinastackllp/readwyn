use super::*;

#[test]
fn tokenizes_tags_attributes_and_text() {
    let tokens: Vec<_> = Tokenizer::new("<a href=\"x&amp;y\" b='2' c=3 d>t&lt;</a><br/>").collect();
    assert_eq!(
        tokens,
        vec![
            Token::Start {
                name: "a",
                attrs: vec![
                    ("href", "x&y".to_owned()),
                    ("b", "2".to_owned()),
                    ("c", "3".to_owned()),
                    ("d", String::new()),
                ],
                self_closing: false,
            },
            Token::Text("t<".to_owned()),
            Token::End { name: "a" },
            Token::Start {
                name: "br",
                attrs: vec![],
                self_closing: true,
            },
        ]
    );
}

#[test]
fn parses_a_tree_with_local_names() {
    let doc = parse_document(
        "<?xml version='1.0'?><package><metadata xmlns:dc='x'>\
             <dc:title>A &amp; B</dc:title><meta name=\"x\" content='y'/>\
             <dc:creator opf:role=\"aut\">C</dc:creator></metadata></package>",
    );
    let title = doc.find("title").expect("a title");
    assert_eq!(title.text(), "A & B");
    let meta = doc.find("meta").expect("a meta");
    assert_eq!(meta.attr("name"), Some("x"));
    assert_eq!(meta.attr("content"), Some("y"));
    assert_eq!(doc.find("creator").unwrap().attr("role"), Some("aut"));
    let metadata = doc.find("metadata").unwrap();
    assert_eq!(metadata.descendants().len(), 3);
}

#[test]
fn each_token_knows_its_source_range() {
    let src = "<p class=\"a\">Fish &amp; chips<!-- c --></p><br/>tail";
    let mut tokenizer = Tokenizer::new(src);
    let mut ranges = Vec::new();
    while tokenizer.next().is_some() {
        ranges.push(&src[tokenizer.token_range()]);
    }
    assert_eq!(
        ranges,
        [
            "<p class=\"a\">",
            "Fish &amp; chips",
            "</p>",
            "<br/>",
            "tail"
        ]
    );
}

#[test]
fn closes_unmatched_elements_leniently() {
    let doc = parse_document("<a><b>one<c>two</b>three</a><d>four");
    assert_eq!(doc.find("a").unwrap().text(), "onetwothree");
    assert_eq!(doc.find("d").unwrap().text(), "four");
    let doc = parse_document("<a>x</z>y</a>");
    assert_eq!(doc.find("a").unwrap().text(), "xy");
}

#[test]
fn deep_nesting_does_not_overflow_the_stack() {
    let src = "<a>".repeat(20_000) + "deep";
    let doc = parse_document(&src);
    assert_eq!(doc.text(), "deep");
}

#[test]
fn fuzz_unmatched_end_tags_after_deep_elements_parse_in_time() {
    ryn_test_rules::cpu::assert_linear(
        "the parse of open elements and of as many end tags that match none",
        400,
        |levels| {
            let (open, end) = ("<a>".repeat(levels), "</b>".repeat(levels));
            (levels, format!("{open}{end}<rootfile/>"))
        },
        |(levels, src)| {
            let tree = parse_document(&src);
            assert_eq!(
                tree.descendants().len(),
                levels + 1,
                "each start tag is an element"
            );
            assert!(
                tree.find("rootfile").is_some(),
                "the element after the deep ones is in the tree"
            );
        },
    );
}

#[test]
fn a_tag_keeps_at_most_the_attribute_limit() {
    let src = format!("<a {}/>after", "b ".repeat(MAX_TAG_ATTRIBUTES + 10));
    let mut tokens = Tokenizer::new(&src);
    match tokens.next() {
        Some(Token::Start {
            attrs,
            self_closing,
            ..
        }) => {
            assert_eq!(attrs.len(), MAX_TAG_ATTRIBUTES);
            assert!(self_closing);
        }
        other => panic!("not a start tag: {other:?}"),
    }
    assert_eq!(tokens.next(), Some(Token::Text("after".to_owned())));
}

#[test]
fn a_document_keeps_at_most_its_limits_of_nodes_and_of_attributes() {
    let names = |doc: &Element| -> Vec<String> {
        let elements = doc.descendants().into_iter();
        elements.map(|e| e.name.clone()).collect()
    };
    for src in ["<a/><b/>text<c/><d/>", "<a/><b/>text<c><d/>more</c>"] {
        let doc = parse_document_within(src, 4, 100);
        assert_eq!(names(&doc), ["a", "b", "c"], "{src}");
    }

    let doc = parse_document_within("<a p='1' q='2'/><b r='3' s='4'/><c t='5'/>", 100, 3);
    let kept: Vec<usize> = doc.descendants().iter().map(|e| e.attrs.len()).collect();
    assert_eq!(kept, [2, 1, 0]);
}

#[test]
fn an_instruction_without_its_question_mark_ends_at_its_first_bracket() {
    let texts = |src: &str| -> Vec<String> {
        Tokenizer::new(src)
            .filter_map(|token| match token {
                Token::Text(text) => Some(text),
                _ => None,
            })
            .collect()
    };
    let word = "<?xml:namespace prefix = o ns = \"urn:schemas-microsoft-com:office:office\" />";
    let html = format!("<p>One{word}<o:p></o:p></p><p>Two</p>");
    assert_eq!(texts(&html), ["One", "Two"]);
    assert_eq!(
        texts(&format!("{html}<?pi x?><p>Three</p>")),
        ["One", "Two", "Three"]
    );
    assert_eq!(
        texts("<?xml version=\"1.0\" encoding=\"utf-8\"><p>One</p>"),
        ["One"]
    );
    assert_eq!(texts("<?x title=\"a>b\"?><p>One</p>"), ["One"]);
    assert_eq!(texts("<?x <b>no</b> ?><p>One</p>"), ["One"]);
    assert_eq!(texts("<p>One</p><?x"), ["One"]);
}
