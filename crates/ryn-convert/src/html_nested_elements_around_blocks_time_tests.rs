use super::*;

use std::time::Duration;

/// Below `MAX_DEPTH` (1,024), so the parser keeps each level.
const DEPTH: usize = 1_000;

/// Cleans `nodes` within the budget. A run under nextest took 0.8 s to 1.5 s of CPU time
/// (2026-12-23), so the budget is more than ten times that. A pass over all the items at each
/// level goes over it.
fn clean(nodes: Vec<Node>) -> Vec<Node> {
    ryn_test_rules::cpu::within_on_stack(
        512 * 1024 * 1024,
        Duration::from_secs(20),
        "the cleaning of nested elements around many blocks",
        move || Cleaner::new().clean(nodes).nodes,
    )
}

fn cleans_in_time(outer: &str, level: &str, inner: &str, item: &str, count: usize) {
    let source = format!(
        "{outer}{}{inner}{}",
        level.repeat(DEPTH),
        item.repeat(count)
    );
    let nodes = parse(&source);
    drop(source);
    let items = count_nodes(&clean(nodes));
    assert!(items >= count, "each block stays");
}

#[test]
fn sec_paragraphs_nested_around_many_blocks_clean_in_time() {
    cleans_in_time("", "<p>", "", "<hr/>", 500_000);
}

#[test]
fn sec_formatting_nested_around_many_blocks_cleans_in_time() {
    cleans_in_time("", "<b>", "", "<hr/>", 100_000);
}

#[test]
fn sec_formatting_nested_around_a_block_of_many_blocks_cleans_in_time() {
    cleans_in_time("", "<b>", "<div>", "<hr/>", 100_000);
}

#[test]
fn sec_unknown_elements_nested_around_many_elements_clean_in_time() {
    cleans_in_time("", "x<unknown>", "", "<b/>", 500_000);
}

#[test]
fn sec_removed_elements_nested_in_a_drawing_clean_in_time() {
    cleans_in_time("<svg>", "x<form>", "", "<g/>", 500_000);
}

#[test]
fn many_paragraphs_without_end_tags_stand_side_by_side() {
    const PARAGRAPHS: usize = 100_000;
    let cleaned = clean(parse(&"<p align=center>Zoo text.\n".repeat(PARAGRAPHS)));
    // Below `MAX_DEPTH`, the text of a paragraph follows its empty element.
    assert!(cleaned.len() >= PARAGRAPHS, "{}", cleaned.len());
    for node in &cleaned {
        let Node::Element(p) = node else { continue };
        assert_eq!(p.name, "p");
        assert!(p.children.iter().all(|c| matches!(c, Node::Text(_))));
    }
}

#[test]
fn many_terms_without_end_tags_stand_side_by_side() {
    const TERMS: usize = 1_000;
    let source = format!("<dl>{}</dl>", "<dt><i>Zoo</i>, 12\n".repeat(TERMS));
    let cleaned = clean(parse(&source));
    let [Node::Element(list)] = &cleaned[..] else {
        panic!("one list")
    };
    let terms = list.children.iter().filter(|n| {
        matches!(n, Node::Element(e) if e.name == "dt"
            && !e.children.iter().any(|c| matches!(c, Node::Element(c) if c.name != "i")))
    });
    assert_eq!(terms.count(), TERMS);
}

#[test]
fn terms_that_hold_a_paragraph_without_end_tags_do_not_nest() {
    const TERMS: usize = 1_000;
    let cleaned = clean(parse(&format!("<dl>{}</dl>", "<dt><p>Zoo\n".repeat(TERMS))));
    let mut deepest = 0;
    let mut work: Vec<(&Node, usize)> = cleaned.iter().map(|n| (n, 1)).collect();
    while let Some((node, level)) = work.pop() {
        if let Node::Element(e) = node {
            deepest = deepest.max(level);
            work.extend(e.children.iter().map(|c| (c, level + 1)));
        }
    }
    assert!(deepest < 10, "the terms nest {deepest} levels deep");
}
