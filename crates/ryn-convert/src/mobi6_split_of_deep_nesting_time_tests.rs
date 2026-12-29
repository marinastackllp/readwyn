use super::*;

use std::time::Duration;

/// Below `html::MAX_DEPTH` (1,024), so the parser keeps each level.
const DEPTH: usize = 1_000;

const ELEMENTS: usize = 20_000;

#[test]
fn sec_the_split_of_a_deep_document_with_a_page_break_ends_in_time() {
    let mut source = "<div>".repeat(DEPTH);
    source.push_str(&"<b/>".repeat(ELEMENTS));
    source.push_str("<p>x</p><mbp:pagebreak/><p>y</p>");
    source.push_str(&"</div>".repeat(DEPTH));
    let nodes = html::parse(&source);
    drop(source);

    let pieces = ryn_test_rules::cpu::within_on_stack(
        512 * 1024 * 1024,
        Duration::from_millis(300),
        "the split of a deep document at its page breaks",
        move || html::split(nodes, &split_kind).len(),
    );
    assert_eq!(
        pieces, 2,
        "the one page break splits the document into two parts"
    );
}
