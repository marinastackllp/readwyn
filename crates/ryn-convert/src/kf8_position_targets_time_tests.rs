use std::time::Duration;

use super::*;

#[test]
fn sec_pos_targets_is_linear_without_off() {
    let links = "kindle:pos:fid:".repeat(30_000);
    let html = format!("<html><body><a href=\"{links}\">x</a></body></html>");
    let found = ryn_test_rules::cpu::within(
        Duration::from_millis(500),
        "the targets of a part with 30,000 position links without an offset",
        move || pos_targets(html.as_bytes()),
    );
    assert!(found.is_empty(), "no target has an offset: {found:?}");
}
