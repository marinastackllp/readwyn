use std::time::Duration;

use ryn_formats::{point_for, position_for_point};

const DEPTH: usize = 2_000;
const LETTERS: usize = 2_000;

#[test]
fn sec_kobo_points_of_a_deeply_nested_chapter_finish_in_time() {
    let html = format!(
        "<html><body>{}{}{}</body></html>",
        "<span>".repeat(DEPTH),
        "a".repeat(LETTERS),
        "</span>".repeat(DEPTH)
    );
    let back = ryn_test_rules::cpu::within(
        Duration::from_millis(500),
        "the Kobo points of a chapter of 2,000 nested elements and 2,000 letters",
        move || {
            [(0, false), (LETTERS, true)].map(|(position, end)| {
                let point = point_for(&html, position, end)?;
                position_for_point(&html, &point)
            })
        },
    );
    assert_eq!(back, [Some(0), Some(LETTERS)]);
}
