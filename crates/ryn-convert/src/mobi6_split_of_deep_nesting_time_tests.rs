//! The split of a MOBI 6 document at its page breaks visits each element once, so a
//! document whose text sits deep in unclosed tags splits in linear time
//! (`docs/security.md`).

use super::*;

use std::time::Duration;

/// The nesting around the content: below `html::MAX_DEPTH` (1,024), so the parser keeps
/// each level. Tag soup with unclosed `<font>` or `<div>` tags nests this deep.
const DEPTH: usize = 1_000;

/// The empty inline elements of the content.
const ELEMENTS: usize = 2_000_000;

#[test]
fn sec_the_split_of_a_deep_document_with_a_page_break_ends_in_time() {
    let mut source = "<div>".repeat(DEPTH);
    source.push_str(&"<b/>".repeat(ELEMENTS));
    // One page break, at a safe place, at the end of the content.
    source.push_str("<p>x</p><mbp:pagebreak/><p>y</p>");
    source.push_str(&"</div>".repeat(DEPTH));
    let nodes = html::parse(&source);
    drop(source);

    // Over the budget of CPU time (`ryn_test_rules::cpu`), the split walks the whole
    // subtree again at each level: a split of a MOBI 6 document of 8 MB, ELEMENTS elements
    // in DEPTH nested `div`s, and one page break.
    // A run under nextest took 0.75 s to 0.85 s of CPU time (2026-12-18), so the budget is
    // about ten times that.
    let pieces = ryn_test_rules::cpu::within_on_stack(
        512 * 1024 * 1024,
        Duration::from_secs(9),
        "the split of a deep document at its page breaks",
        move || html::split(nodes, &split_kind).len(),
    );
    assert_eq!(
        pieces, 2,
        "the one page break splits the document into two parts"
    );
}
