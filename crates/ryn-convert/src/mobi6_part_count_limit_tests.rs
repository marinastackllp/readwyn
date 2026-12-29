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

#[test]
fn sec_many_page_breaks_give_a_bounded_count_of_chapters_with_the_whole_text() {
    let words: Vec<String> = (0..27).map(|i| format!("Part {i}.")).collect();
    let source = format!(
        "<html><body><p>{}</p></body></html>",
        words.join("</p><mbp:pagebreak/><p>")
    );
    let (nodes, head) = html::take_head(html::parse(&source));
    let parts = build_parts_within(nodes, &head, "Zoo Book", None, &[], 10);
    assert_eq!(parts.chapters.len(), 9, "three parts go into one chapter");
    let mut text = String::new();
    for chapter in &parts.chapters {
        text_of(&chapter.doc.nodes, &mut text);
    }
    assert_eq!(text, words.concat());
}

#[test]
fn a_few_page_breaks_give_a_chapter_each() {
    let (nodes, head) = html::take_head(html::parse(
        "<html><body><p>a</p><mbp:pagebreak/><p>b</p><mbp:pagebreak/><p>c</p></body></html>",
    ));
    let parts = build_parts(nodes, &head, "Title", None, &[]);
    assert_eq!(parts.chapters.len(), 3);
}
