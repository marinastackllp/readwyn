use std::collections::BTreeSet;
use std::time::Duration;

use super::*;

#[test]
fn sec_anchor_parts_of_a_large_part_with_many_targets_finish() {
    let html = vec![b'x'; 512 << 10];
    let positions: BTreeSet<usize> = (0..html.len()).step_by(16).collect();
    let expected: String = positions
        .iter()
        .map(|p| format!("<a id=\"{ANCHOR}{p}\"></a>xxxxxxxxxxxxxxxx"))
        .collect();
    let assembled = Assembled {
        parts: vec![Part { start: 0, html }],
        flows: Vec::new(),
        fragments: Vec::new(),
    };
    let parts = ryn_test_rules::cpu::within(
        Duration::from_secs(1),
        "the anchors of a part of 512 KB with 32,768 targets",
        move || anchor_parts(&assembled, &positions),
    );
    assert_eq!(parts.len(), 1);
    assert!(
        parts[0] == expected.as_bytes(),
        "each anchor stands before its place, and the text stays"
    );
}
