use super::*;

fn text_of(nodes: &[Node], out: &mut String) {
    for node in nodes {
        match node {
            Node::Text(t) => out.push_str(t),
            Node::Element(e) => text_of(&e.children, out),
            Node::Raw(_) => {}
        }
    }
}

/// 100,000 page breaks: a page break after each short
/// paragraph. A chapter for each page break gives more files than an EPUB reader opens.
#[test]
fn sec_many_page_breaks_give_a_bounded_count_of_chapters_with_the_whole_text() {
    let breaks = MAX_PARTS * 2 + 7;
    let mut source = String::from("<html><body>");
    for i in 0..breaks {
        source.push_str(&format!("<p>Part {i}.</p><mbp:pagebreak/>"));
    }
    source.push_str("<p>Zoo text.</p></body></html>");
    let (nodes, head) = html::take_head(html::parse(&source));
    let parts = build_parts(nodes, &head, "Zoo Book", None, &[]);
    assert!(
        parts.chapters.len() <= MAX_PARTS,
        "{} page breaks give {} chapters",
        breaks,
        parts.chapters.len()
    );
    assert!(
        parts.chapters.len() > MAX_PARTS / 2,
        "the page breaks still split the text ({} chapters)",
        parts.chapters.len()
    );
    let mut text = String::new();
    for chapter in &parts.chapters {
        text_of(&chapter.doc.nodes, &mut text);
        text.push('\n');
    }
    let mut at = 0;
    for i in [0, 1, MAX_PARTS, breaks - 1] {
        let wanted = format!("Part {i}.");
        let found = text[at..]
            .find(&wanted)
            .unwrap_or_else(|| panic!("the chapters lack “{wanted}” in its place"));
        at += found + wanted.len();
    }
    assert!(
        text[at..].contains("Zoo text."),
        "the chapters lack the text after the last page break"
    );
}

#[test]
fn a_few_page_breaks_give_a_chapter_each() {
    let (nodes, head) = html::take_head(html::parse(
        "<html><body><p>a</p><mbp:pagebreak/><p>b</p><mbp:pagebreak/><p>c</p></body></html>",
    ));
    let parts = build_parts(nodes, &head, "Title", None, &[]);
    assert_eq!(parts.chapters.len(), 3);
}
