use super::*;

use std::time::Duration;

/// `levels` elements, each after the text `before` in the one around it, and `inner` in the last.
pub(super) fn nested(name: &str, levels: usize, before: &str, inner: Vec<Node>) -> Vec<Node> {
    (0..levels).fold(inner, |children, _| {
        let mut element = Element::new(name);
        element.children = children;
        let text = (!before.is_empty()).then(|| Node::Text(before.to_owned()));
        text.into_iter().chain([Node::Element(element)]).collect()
    })
}

pub(super) fn empty(name: &str, count: usize) -> Vec<Node> {
    vec![Node::Element(Element::new(name)); count]
}

/// A text costs the cleaner least, so the moves of the texts at each level show.
pub(super) fn texts(count: usize) -> Vec<Node> {
    vec![Node::Text("x".to_owned()); count]
}

/// The levels and the items grow together, so a pass over all the items at each level is a square.
/// `tree` gets the count of the levels and of the items, and `work` gives the nodes that stay.
pub(super) fn linear_in_levels_and_items(
    what: &'static str,
    levels: usize,
    tree: fn(usize, usize) -> Vec<Node>,
    work: fn(Vec<Node>) -> Vec<Node>,
) {
    const ITEMS_OF_A_LEVEL: usize = 4;
    assert!(4 * levels < MAX_DEPTH, "the parser keeps each level");
    ryn_test_rules::cpu::within_on_stack(
        512 * 1024 * 1024,
        Duration::from_secs(5),
        what,
        move || {
            ryn_test_rules::cpu::assert_linear(
                what,
                levels,
                |levels| {
                    let items = levels * ITEMS_OF_A_LEVEL;
                    (items, tree(levels, items))
                },
                |(items, nodes)| {
                    let nodes = work(nodes);
                    assert!(count_nodes(&nodes) >= items, "each item stays");
                },
            );
        },
    );
}

pub(super) const LEVELS: usize = 125;

fn cleans_in_linear_time(tree: fn(usize, usize) -> Vec<Node>) {
    linear_in_levels_and_items(
        "the cleaning of nested elements around many blocks",
        LEVELS,
        tree,
        |nodes| Cleaner::new().clean(nodes).nodes,
    );
}

#[test]
fn sec_paragraphs_nested_around_many_blocks_clean_in_time() {
    cleans_in_linear_time(|levels, items| nested("p", levels, "", empty("hr", items)));
}

fn formatting_cleans_in_linear_time(tree: fn(usize, usize) -> Vec<Node>) {
    linear_in_levels_and_items(
        "the split of formatting around many blocks",
        40,
        tree,
        |nodes| {
            let mut copies = Copies::for_nodes(&nodes);
            let steps = count_nodes(&nodes) * STEPS_PER_NODE;
            assert_eq!(copies.steps, steps.max(MIN_STEPS));
            copies.steps = steps;
            let nodes = open_all_groups(fix(nodes, Model::Flow, &mut copies));
            assert_eq!(copies.left, 0, "the limit of the steps ends the split");
            nodes
        },
    );
}

#[test]
fn sec_formatting_nested_around_many_blocks_cleans_in_time() {
    formatting_cleans_in_linear_time(|levels, items| nested("b", levels, "", empty("hr", items)));
}

#[test]
fn sec_formatting_nested_around_a_block_of_many_blocks_cleans_in_time() {
    formatting_cleans_in_linear_time(|levels, items| {
        nested("b", levels, "", nested("div", 1, "", empty("hr", items)))
    });
}

#[test]
fn sec_unknown_elements_nested_around_many_texts_clean_in_time() {
    cleans_in_linear_time(|levels, items| nested("unknown", levels, "x", texts(items)));
}

#[test]
fn sec_removed_elements_nested_in_a_drawing_clean_in_time() {
    cleans_in_linear_time(|levels, items| {
        let removed = nested("form", levels, "x", texts(items));
        nested("svg", 1, "", removed)
    });
}

fn clean(nodes: Vec<Node>) -> Vec<Node> {
    ryn_test_rules::cpu::within_on_stack(
        512 * 1024 * 1024,
        Duration::from_millis(700),
        "the cleaning of elements without end tags",
        move || Cleaner::new().clean(nodes).nodes,
    )
}

#[test]
fn many_paragraphs_without_end_tags_stand_side_by_side() {
    const PARAGRAPHS: usize = MAX_DEPTH + 50;
    let cleaned = clean(parse(&"<p align=center>Zoo text.\n".repeat(PARAGRAPHS)));
    // Deeper than `MAX_DEPTH`, the text of a paragraph follows its empty element.
    assert!(cleaned.len() >= PARAGRAPHS, "{}", cleaned.len());
    for node in &cleaned {
        let Node::Element(p) = node else { continue };
        assert_eq!(p.name, "p");
        assert!(p.children.iter().all(|c| matches!(c, Node::Text(_))));
    }
}

#[test]
fn many_terms_without_end_tags_stand_side_by_side() {
    const TERMS: usize = 200;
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
    const TERMS: usize = 200;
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
