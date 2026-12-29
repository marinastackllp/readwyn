use super::*;

use std::time::Duration;

#[test]
fn sec_a_deep_document_with_unmatched_end_tags_keeps_each_element_on_a_small_stack() {
    const LEVELS: usize = 10_000;
    let src = format!(
        "{}{}<rootfile/>",
        "<a>".repeat(LEVELS),
        "</b>".repeat(LEVELS)
    );
    let (elements, found) = ryn_test_rules::cpu::within_on_stack(
        512 * 1024,
        Duration::from_millis(500),
        "the parse of 10,000 open elements and 10,000 end tags that match none",
        move || {
            let doc = parse(&src);
            assert_eq!(doc.text(), "");
            (doc.descendants().len(), doc.find("rootfile").is_some())
        },
    );
    assert_eq!(elements, LEVELS + 1, "each start tag is an element");
    assert!(found, "the element after the deep ones is in the tree");
}
