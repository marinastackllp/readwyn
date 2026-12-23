use super::*;

use std::time::Duration;

/// Below `MAX_DEPTH` (1,024), so the parser keeps each level.
const DEPTH: usize = 1_000;

const ELEMENTS: usize = 1_000_000;

#[test]
fn sec_the_cleaning_of_lists_nested_without_items_ends_in_time() {
    let mut source = "<ul>".repeat(DEPTH);
    source.push_str(&"<b/>".repeat(ELEMENTS));
    source.push_str(&"</ul>".repeat(DEPTH));
    let nodes = parse(&source);
    drop(source);

    // A run under nextest takes 2.1 s to 2.8 s of CPU time, so the budget is about ten times that.
    let top = ryn_test_rules::cpu::within_on_stack(
        512 * 1024 * 1024,
        Duration::from_secs(30),
        "the cleaning of lists nested without items",
        move || Cleaner::new().clean(nodes).nodes.len(),
    );
    assert_eq!(top, 1, "the outer list stays one node");
}

#[test]
fn a_list_in_a_list_gets_an_item_without_a_bullet_and_its_runs_get_items() {
    let nodes = parse("<ul><ul><b>x</b><li>y</li></ul></ul>");
    let cleaned = Cleaner::new().clean(nodes);
    let doc = Document {
        nodes: cleaned.nodes,
        ..Document::default()
    };
    let xhtml = doc.to_xhtml();
    assert!(
        xhtml.contains(
            "<ul><li class=\"ryn-nobullet\"><ul><li class=\"ryn-nobullet\"><b>x</b></li>\n\
             <li>y</li>\n</ul>\n</li>\n</ul>"
        ),
        "{xhtml}"
    );
}
