use std::collections::BTreeSet;

use super::*;

#[test]
fn sec_anchor_parts_of_a_large_part_with_many_targets_finish() {
    const TEXT: &str = "xxxxxxxxxxxxxxxx";
    ryn_test_rules::cpu::assert_linear(
        "the anchors of a part with many targets",
        500,
        |targets| {
            let html = TEXT.repeat(targets).into_bytes();
            let positions: BTreeSet<usize> = (0..html.len()).step_by(TEXT.len()).collect();
            let expected: String = positions
                .iter()
                .map(|p| format!("<a id=\"{ANCHOR}{p}\"></a>{TEXT}"))
                .collect();
            let assembled = Assembled {
                parts: vec![Part { start: 0, html }],
                flows: Vec::new(),
                fragments: Vec::new(),
            };
            (assembled, positions, expected)
        },
        |(assembled, positions, expected)| {
            let parts = anchor_parts(&assembled, &positions);
            assert_eq!(parts.len(), 1);
            assert!(
                parts[0] == expected.as_bytes(),
                "each anchor stands before its place, and the text stays"
            );
        },
    );
}
