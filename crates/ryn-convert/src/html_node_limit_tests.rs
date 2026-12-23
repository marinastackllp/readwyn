//! `parse_within` stops a document at its limit of tokens that make a node:
//! the tree keeps the first part of the document.

use super::*;

/// The visible text of the nodes.
fn text_of(nodes: &[Node]) -> String {
    let mut out = String::new();
    collect_text(nodes, &mut out);
    out
}

#[test]
fn a_document_stops_before_the_first_token_over_the_limit() {
    let html = "<p>a</p><p>b</p><p>c</p>";
    let within = parse_within(html, 4);
    assert_eq!(within.used, 4);
    assert!(within.cut);
    let text = text_of(&within.nodes);
    assert!(text.contains('a') && text.contains('b'), "{text}");
    assert!(!text.contains('c'), "{text}");
}

#[test]
fn a_document_under_the_limit_parses_as_a_whole() {
    let html = "<div><p>a</p><p>b</p></div>";
    let within = parse_within(html, 100);
    assert_eq!(within.used, 5);
    assert!(!within.cut);
    assert_eq!(within.nodes, parse(html));
}

#[test]
fn the_open_elements_close_at_the_cut() {
    let html = "<div><p>first</p><p>second</p><p>third</p></div><p>after</p>";
    let nodes = parse_within(html, 5).nodes;
    // The `div` holds the paragraphs up to the cut, and nothing follows it.
    assert_eq!(nodes.len(), 1);
    let Node::Element(div) = &nodes[0] else {
        panic!("{nodes:?}");
    };
    assert_eq!(div.name, "div");
    assert_eq!(
        div.text().split_whitespace().collect::<Vec<_>>(),
        ["first", "second"]
    );
}
