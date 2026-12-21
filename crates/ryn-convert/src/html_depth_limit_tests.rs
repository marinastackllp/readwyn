use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use super::*;
use ryn_formats::ChapterText;

fn canonical(html: &str) -> String {
    ChapterText::parse(html).text()
}

/// The document of `html` after the steps of the converter, as XHTML.
fn clean_html(html: &str) -> String {
    let (nodes, head) = take_head(parse(html));
    let cleaned = Cleaner::new().clean(nodes);
    Document {
        title: head.title.unwrap_or_default(),
        nodes: cleaned.nodes,
        body_attrs: head.body_attrs,
        ..Document::default()
    }
    .to_xhtml()
}

/// The deepest nesting of elements in `nodes`, counted without recursion.
fn depth(nodes: &[Node]) -> usize {
    let mut deepest = 0;
    let mut work: Vec<(&Node, usize)> = nodes.iter().map(|n| (n, 1)).collect();
    while let Some((node, level)) = work.pop() {
        if let Node::Element(e) = node {
            deepest = deepest.max(level);
            work.extend(e.children.iter().map(|c| (c, level + 1)));
        }
    }
    deepest
}

fn first_element(nodes: &[Node]) -> Option<&Element> {
    nodes.iter().find_map(|n| match n {
        Node::Element(e) => Some(e),
        _ => None,
    })
}

/// The element at `level` (1 is the first element of `nodes`) of a chain of first
/// elements.
fn at_level(nodes: &[Node], level: usize) -> &Element {
    let mut current = first_element(nodes).expect("an element");
    for _ in 1..level {
        current = first_element(&current.children).expect("a deeper element");
    }
    current
}

/// Runs `work` on a thread with a large stack (the steps after `parse` recurse once for
/// each level, with large frames in a debug build), and fails after 60 s.
fn on_large_stack(work: impl FnOnce() + Send + 'static) {
    let (done, finished) = mpsc::channel();
    thread::Builder::new()
        .stack_size(256 * 1024 * 1024)
        .spawn(move || {
            work();
            let _ = done.send(());
        })
        .expect("a thread");
    finished
        .recv_timeout(Duration::from_secs(60))
        .expect("the work ends within 60 s without a panic");
}

#[test]
fn many_unclosed_tags_give_a_tree_of_at_most_max_depth() {
    on_large_stack(|| {
        let mut html = "<b>".repeat(100_000);
        html.push_str("deep");
        let nodes = parse(&html);
        // MAX_DEPTH open elements. The `b` elements below them have no attributes: they
        // add no element (`MAX_BARE_PHANTOMS`).
        assert_eq!(depth(&nodes), MAX_DEPTH);
        let text: String = nodes
            .iter()
            .map(|n| match n {
                Node::Element(e) => e.text(),
                _ => String::new(),
            })
            .collect();
        assert_eq!(text, "deep");
    });
}

#[test]
fn the_end_tag_of_a_phantom_closes_the_phantom_only() {
    on_large_stack(|| {
        let mut html = "<b>".repeat(MAX_DEPTH);
        html.push_str("<i class=\"k\">x</i>y");
        let nodes = parse(&html);
        let deepest = at_level(&nodes, MAX_DEPTH);
        assert_eq!(deepest.name, "b");
        assert_eq!(deepest.children.len(), 3, "{:?}", deepest.children);
        let Node::Element(i) = &deepest.children[0] else {
            panic!("an empty `i` in place: {:?}", deepest.children);
        };
        assert_eq!(i.name, "i");
        assert_eq!(i.attr("class"), Some("k"));
        assert!(i.children.is_empty(), "{:?}", i.children);
        assert_eq!(
            deepest.children[1..],
            [Node::Text("x".to_owned()), Node::Text("y".to_owned())]
        );
        assert_eq!(depth(&nodes), MAX_DEPTH + 1);
    });
}

#[test]
fn an_element_below_the_limit_keeps_its_id() {
    on_large_stack(|| {
        let mut html = "<span>".repeat(MAX_DEPTH + 5);
        html.push_str("<a id=\"ryn-fp7\"></a><p id=\"target\">text</p>");
        let (nodes, _) = take_head(parse(&html));
        let cleaned = Cleaner::new().clean(nodes);
        assert!(cleaned.ids.contains("ryn-fp7"), "{:?}", cleaned.ids);
        assert!(cleaned.ids.contains("target"), "{:?}", cleaned.ids);
    });
}

#[test]
fn unclosed_page_breaks_beyond_the_limit_still_split_the_chapters() {
    on_large_stack(|| {
        let chapters = MAX_DEPTH + 50;
        let mut html = String::new();
        for k in 0..chapters {
            html.push_str(&format!(
                "<mbp:pagebreak><a id=\"{}{k}\"></a><h2>Chapter {k}</h2><p>Text <i>{k}</i>.</p>",
                crate::mobi6::ANCHOR
            ));
        }
        let (nodes, head) = take_head(parse(&html));
        let parts = crate::mobi6::build_parts(nodes, &head, "Book", None, &[]);
        assert_eq!(parts.chapters.len(), chapters);
        for k in [0, MAX_DEPTH - 1, MAX_DEPTH, MAX_DEPTH + 1, chapters - 1] {
            let anchor = format!("{}{k}", crate::mobi6::ANCHOR);
            assert_eq!(
                parts.ids.get(&anchor).map(|(index, _)| *index),
                Some(k),
                "the chapter of {anchor}"
            );
            let xhtml = parts.chapters[k].doc.to_xhtml();
            assert!(
                canonical(&xhtml).contains(&format!("Chapter {k} Text {k}.")),
                "chapter {k}:\n{xhtml}"
            );
        }
    });
}

#[test]
fn a_phantom_block_keeps_the_canonical_text() {
    on_large_stack(|| {
        let mut html = "<span>".repeat(MAX_DEPTH + 10);
        html.push_str("a<div>b<p>c</p>d</div>e<br/>f");
        let out = clean_html(&html);
        assert_eq!(canonical(&html), "a b c d e f");
        assert_eq!(canonical(&out), canonical(&html), "\n{out}");
    });
}

#[test]
fn the_content_of_a_phantom_title_is_dropped_and_a_style_goes_to_the_head() {
    on_large_stack(|| {
        let mut html = "<span>".repeat(MAX_DEPTH);
        html.push_str("<title>t<br/>u</title>x<style>p { color: red }</style>y");
        let out = clean_html(&html);
        assert_eq!(canonical(&html), "xy");
        assert_eq!(canonical(&out), "xy", "\n{out}");
        assert!(!out.contains("color"), "{out}");
        let (_, head) = take_head(parse(&html));
        assert!(
            head.styles.iter().any(|s| s.contains("color: red")),
            "{:?}",
            head.styles
        );
    });
}

#[test]
fn an_end_tag_closes_the_phantoms_inside_its_element() {
    on_large_stack(|| {
        let mut html = String::from("<div>");
        html.push_str(&"<span>".repeat(MAX_DEPTH + 50));
        html.push_str("a</div>b");
        let nodes = parse(&html);
        // The `div` holds the chain; "b" follows it at the top.
        assert!(
            matches!(nodes.last(), Some(Node::Text(t)) if t == "b"),
            "{:?}",
            nodes.last()
        );
        let out = clean_html(&html);
        assert_eq!(canonical(&out), "a b", "\n{out}");
    });
}

#[test]
fn end_tags_without_an_open_element_end_in_time() {
    on_large_stack(|| {
        let mut html = "<i>".repeat(200_000);
        html.push_str(&"</b>".repeat(200_000));
        html.push('x');
        let nodes = parse(&html);
        assert!(depth(&nodes) <= MAX_DEPTH + 1);
    });
}

#[test]
fn the_text_inside_200000_nested_elements_stays() {
    on_large_stack(|| {
        let mut html = String::from("<html><head><title>T</title></head><body>");
        html.push_str(&"<DIV>".repeat(200_000));
        html.push_str("<P>Zoo deep text.</P>");
        html.push_str(&"</DIV>".repeat(200_000));
        html.push_str("<p>After.</p></body></html>");
        // The limit of nodes of a content document of the converter.
        let within = parse_within(&html, 200_000);
        let (nodes, used) = (within.nodes, within.used);
        assert!(used < 200_000, "{used} nodes");
        assert!(depth(&nodes) <= MAX_DEPTH + 1);
        let out = clean_html(&html);
        let text = canonical(&out);
        assert!(text.contains("Zoo deep text."), "{text}");
        assert!(text.contains("After."), "{text}");
        assert_eq!(text, canonical(&html));
    });
}

#[test]
fn a_phantom_with_attributes_or_of_another_element_keeps_its_element() {
    on_large_stack(|| {
        let mut html = "<div>".repeat(MAX_DEPTH);
        html.push_str("<div class=\"k\">a</div><h2>b</h2>c");
        let nodes = parse(&html);
        let deepest = at_level(&nodes, MAX_DEPTH);
        let names: Vec<&str> = deepest
            .children
            .iter()
            .filter_map(|n| match n {
                Node::Element(e) => Some(e.name.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(names, ["div", "h2"], "{:?}", deepest.children);
    });
}
