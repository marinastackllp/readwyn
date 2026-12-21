use super::*;
use ryn_formats::ChapterText;

/// The elements named `name` in `nodes`, counted without recursion.
fn count_named(nodes: &[Node], name: &str) -> usize {
    let mut count = 0;
    let mut work: Vec<&Node> = nodes.iter().collect();
    while let Some(node) = work.pop() {
        if let Node::Element(e) = node {
            if e.name == name {
                count += 1;
            }
            work.extend(e.children.iter());
        }
    }
    count
}

/// `levels` unclosed `b` start tags, then `paragraphs` paragraphs inside the deepest one.
fn formatting_around_blocks(levels: usize, paragraphs: usize) -> String {
    format!(
        "<body>{}{}</body>",
        "<b>".repeat(levels),
        "<p>Zoo text.</p>".repeat(paragraphs)
    )
}

/// Formatting copied into blocks: 1,000 nested `b`
/// elements around 100,000 paragraphs gave a copy of each `b` in each paragraph, 10^8
/// elements. The copies stay within `COPIES_PER_NODE` for each node of the document.
#[test]
fn sec_formatting_around_blocks_gets_a_bounded_count_of_copies() {
    const LEVELS: usize = 50;
    const PARAGRAPHS: usize = 2_000;
    let (nodes, _) = take_head(parse(&formatting_around_blocks(LEVELS, PARAGRAPHS)));
    let budget = count_nodes(&nodes)
        .saturating_mul(COPIES_PER_NODE)
        .max(MIN_SHELL_COPIES);
    let cleaned = Cleaner::new().clean(nodes);
    let copies = count_named(&cleaned.nodes, "b");
    assert!(
        copies <= LEVELS + budget,
        "the document keeps {copies} b elements, with a budget of {budget}"
    );
    assert_eq!(count_named(&cleaned.nodes, "p"), PARAGRAPHS);
}

/// The text and the gaps of the document stay after the copies run out.
#[test]
fn sec_the_text_stays_after_the_copies_run_out() {
    let html = formatting_around_blocks(50, 2_000);
    let (nodes, head) = take_head(parse(&html));
    let cleaned = Cleaner::new().clean(nodes);
    let xhtml = Document {
        title: head.title.unwrap_or_default(),
        nodes: cleaned.nodes,
        body_attrs: head.body_attrs,
        ..Document::default()
    }
    .to_xhtml();
    assert_eq!(
        ChapterText::parse(&xhtml).text(),
        ChapterText::parse(&html).text()
    );
}

/// A few levels of formatting around some blocks get a copy in each block, as before.
#[test]
fn a_short_document_keeps_the_formatting_of_each_block() {
    let (nodes, _) = take_head(parse(&formatting_around_blocks(3, 10)));
    let cleaned = Cleaner::new().clean(nodes);
    assert_eq!(count_named(&cleaned.nodes, "b"), 3 * 10);
}

/// The ID of a split element stays where the element started, also after the copies
/// run out.
#[test]
fn the_id_of_a_split_element_stays_after_the_copies_run_out() {
    let mut copies = Copies { left: 0 };
    let mut b = Element::new("b");
    b.set_attr("id", "start");
    let mut p = Element::new("p");
    p.children.push(Node::Text("Zoo text.".to_owned()));
    b.children.push(Node::Element(p));
    let pieces = split_around_flow(b, &mut copies);
    let names: Vec<(&str, Option<&str>)> = pieces
        .iter()
        .filter_map(|n| match n {
            Node::Element(e) => Some((e.name.as_str(), e.attr("id"))),
            _ => None,
        })
        .collect();
    assert_eq!(names, vec![("span", Some("start")), ("p", None)]);
}
