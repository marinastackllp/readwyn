use super::*;

use std::time::Duration;

/// Below `MAX_DEPTH` (1,024), so the parser keeps each level.
const DEPTH: usize = 1_000;

const LINES: usize = 60_000;

#[test]
fn sec_the_cleaning_of_many_links_that_are_not_closed_ends_in_time() {
    let mut source = "<a href=\"#x\">".repeat(DEPTH);
    source.push_str("<a href=\"#c\">c</a>");
    source.push_str(&"x<br>".repeat(LINES));
    let nodes = parse(&source);
    drop(source);

    // A move of the lines at each link goes over the budget.
    let top = ryn_test_rules::cpu::within_on_stack(
        512 * 1024 * 1024,
        Duration::from_millis(1_200),
        "the cleaning of links that are not closed",
        move || Cleaner::new().clean(nodes).nodes.len(),
    );
    assert!(top > LINES, "{top} nodes");
}
