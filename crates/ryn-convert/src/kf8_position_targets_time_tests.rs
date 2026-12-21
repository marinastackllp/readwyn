use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use super::*;

#[test]
fn sec_pos_targets_is_linear_without_off() {
    // About 6 MB: some 420,000 matches of `kindle:pos:fid:`, and no `:off:` anywhere.
    let unit = b"kindle:pos:fid:";
    let mut html = Vec::with_capacity(unit.len() * 420_000 + 64);
    html.extend_from_slice(b"<html><body><a href=\"");
    for _ in 0..420_000 {
        html.extend_from_slice(unit);
    }
    html.extend_from_slice(b"\">x</a></body></html>");

    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let found = pos_targets(&html);
        let _ = tx.send(found);
    });
    let found = rx
        .recv_timeout(Duration::from_secs(10))
        .expect("pos_targets did not finish within 10 s on a part of repeated kindle:pos:fid:");
    assert!(found.is_empty(), "no target has an offset: {found:?}");
}
