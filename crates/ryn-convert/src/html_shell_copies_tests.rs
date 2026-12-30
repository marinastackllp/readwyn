use super::*;
use ryn_formats::ChapterText;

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

fn formatting_around_blocks(levels: usize, paragraphs: usize) -> String {
    format!(
        "<body>{}{}</body>",
        "<b>".repeat(levels),
        "<p>Zoo text.</p>".repeat(paragraphs)
    )
}

#[test]
fn sec_formatting_around_blocks_gets_a_bounded_count_of_copies() {
    const LEVELS: usize = 50;
    const PARAGRAPHS: usize = 600;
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

#[test]
fn sec_the_text_stays_after_the_copies_run_out() {
    const LEVELS: usize = 30;
    const PARAGRAPHS: usize = 60;
    const { assert!(LEVELS * PARAGRAPHS > MIN_SHELL_COPIES) };
    let html = formatting_around_blocks(LEVELS, PARAGRAPHS);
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

#[test]
fn a_short_document_keeps_the_formatting_of_each_block() {
    let (nodes, _) = take_head(parse(&formatting_around_blocks(3, 10)));
    let cleaned = Cleaner::new().clean(nodes);
    assert_eq!(count_named(&cleaned.nodes, "b"), 3 * 10);
}

#[test]
fn the_id_of_a_split_element_stays_after_the_copies_run_out() {
    let mut copies = Copies {
        left: 0,
        ..Copies::for_nodes(&[])
    };
    let mut b = Element::new("b");
    b.set_attr("id", "start");
    let mut p = Element::new("p");
    p.children.push(Node::Text("Zoo text.".to_owned()));
    b.children.push(Node::Element(p));
    let pieces = open_groups(split_around_flow(b, &mut copies));
    let names: Vec<(&str, Option<&str>)> = pieces
        .iter()
        .filter_map(|n| match n {
            Node::Element(e) => Some((e.name.as_str(), e.attr("id"))),
            _ => None,
        })
        .collect();
    assert_eq!(names, vec![("span", Some("start")), ("p", None)]);
}

fn markup_bytes(nodes: &[Node]) -> usize {
    let mut bytes = 0;
    let mut work: Vec<&Node> = nodes.iter().collect();
    while let Some(node) = work.pop() {
        if let Node::Element(e) = node {
            bytes += e.name.len() + e.raw_name.len();
            bytes += e
                .attrs
                .iter()
                .map(|(n, v)| n.len() + v.len())
                .sum::<usize>();
            work.extend(e.children.iter());
        }
    }
    bytes
}

const LARGE_TITLE: usize = 64 * 1024;

#[test]
fn sec_the_copies_of_a_large_attribute_stay_within_a_limit() {
    const PARAGRAPHS: usize = 200;
    let html = format!(
        "<body><b hidden title=\"{}\">{}</b></body>",
        "A".repeat(LARGE_TITLE),
        "<p>Zoo text.</p>".repeat(PARAGRAPHS)
    );
    let (nodes, _) = take_head(parse(&html));
    let cleaned = Cleaner::new().clean(nodes);
    let bytes = markup_bytes(&cleaned.nodes);
    assert!(bytes <= 1 << 20, "the elements take {bytes} bytes");
    assert_eq!(count_named(&cleaned.nodes, "b"), PARAGRAPHS);
    let document = Document {
        nodes: cleaned.nodes,
        ..Document::default()
    };
    assert_eq!(
        ChapterText::parse(&document.to_xhtml()).text(),
        ChapterText::parse(&html).text()
    );
}

fn chapters_copy_within_a_limit(tag: &str) {
    const PARTS: usize = 1_024;
    let html = format!("{tag}{}", "<p>Zoo text.</p><hr/>".repeat(PARTS));
    let parts = split(parse(&html), &|e| match e.name.as_str() {
        "hr" => Split::Marker,
        _ => Split::No,
    });
    assert_eq!(parts.len(), PARTS + 1);
    let bytes: usize = parts.iter().map(|part| markup_bytes(part)).sum();
    assert!(bytes <= 16 << 20, "the elements take {bytes} bytes");
    for part in &parts {
        assert!(
            matches!(&part[..], [Node::Element(e)] if hides_text(e)),
            "each part stays hidden"
        );
    }
}

#[test]
fn sec_the_chapters_of_an_element_copy_a_large_attribute_within_a_limit() {
    let title = "A".repeat(LARGE_TITLE);
    chapters_copy_within_a_limit(&format!("<div hidden title=\"{title}\">"));
}

#[test]
fn sec_the_chapters_of_an_element_copy_a_long_name_within_a_limit() {
    let name = "a".repeat(LARGE_TITLE);
    chapters_copy_within_a_limit(&format!("<{name} hidden>"));
}
