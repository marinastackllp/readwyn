use std::collections::BTreeSet;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use super::*;

#[test]
fn sec_anchor_parts_of_a_large_part_with_many_targets_finish() {
    let html = vec![b'x'; 2 << 20];
    let positions: BTreeSet<usize> = (0..html.len()).step_by(64).collect();
    let count = positions.len();
    let assembled = Assembled {
        parts: vec![Part { start: 0, html }],
        flows: Vec::new(),
        fragments: Vec::new(),
    };
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let parts = anchor_parts(&assembled, &positions);
        let _ = tx.send(parts.iter().map(Vec::len).sum::<usize>());
    });
    let got = rx.recv_timeout(Duration::from_secs(10));
    assert!(
        got.is_ok(),
        "the anchors of a part of 2 MB with {count} targets took more than 10 s"
    );
    // Each target gets its anchor: the output is longer than the part.
    assert!(got.unwrap() > 2 << 20);
}
