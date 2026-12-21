//! The cleaner fixes each node once: the run that a new wrapper (`li`, `dd`, `td`, `tr`)
//! takes is already fixed, so a list nested directly in a list cleans in linear time
//! (`docs/security.md`).

use super::*;

use std::time::Duration;

/// Lists nested directly in lists, below `MAX_DEPTH` (1,024), so the parser keeps each
/// level. A `ul` directly inside a `ul` is a common error of hand-made HTML.
const DEPTH: usize = 1_000;

/// The empty inline elements in the innermost list.
const ELEMENTS: usize = 1_000_000;

#[test]
fn sec_the_cleaning_of_lists_nested_without_items_ends_in_time() {
    let mut source = "<ul>".repeat(DEPTH);
    source.push_str(&"<b/>".repeat(ELEMENTS));
    source.push_str(&"</ul>".repeat(DEPTH));
    let nodes = parse(&source);
    drop(source);

    // Over the budget of CPU time (`ryn_test_rules::cpu`), the wrapper of each level fixes
    // the already fixed subtree again: a document of 4 MB, ELEMENTS elements in DEPTH lists
    // nested without `li`.
    // A run under nextest took 2.1 s to 2.8 s of CPU time (2026-12-18), so the budget is
    // about ten times that.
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
