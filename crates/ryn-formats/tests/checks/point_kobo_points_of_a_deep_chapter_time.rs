use std::time::Duration;

use ryn_formats::{point_for, position_for_point};

/// A chapter with 100,000 nested `span` elements around 100,000 characters (about
/// 1.4 MB). A walk that copies the steps of every open element for each character copies
/// about 1e10 steps, and the compare of `position_for_point` reads about as many again. A
/// quiet run takes 2.6 s of CPU time. The budget of 30 s is about 10 times that: a budget
/// of 10 s failed in the gate of a loaded server.
#[test]
fn sec_kobo_points_of_a_deeply_nested_chapter_finish_in_time() {
    let depth = 100_000;
    let count = 100_000;
    let mut html = String::with_capacity(depth * 13 + count + 64);
    html.push_str("<html><body>");
    for _ in 0..depth {
        html.push_str("<span>");
    }
    for _ in 0..count {
        html.push('a');
    }
    for _ in 0..depth {
        html.push_str("</span>");
    }
    html.push_str("</body></html>");

    let (start, end, back) = ryn_test_rules::cpu::within(
        Duration::from_secs(30),
        "the Kobo points of a chapter of 100,000 nested elements and 100,000 characters",
        move || {
            // The sync of one highlight: the start and the end point, and the way back.
            let start = point_for(&html, 0, false);
            let end = point_for(&html, count, true);
            let back = (
                start.as_deref().and_then(|p| position_for_point(&html, p)),
                end.as_deref().and_then(|p| position_for_point(&html, p)),
            );
            (start.is_some(), end.is_some(), back)
        },
    );
    assert!(start && end, "the chapter has text, so both points exist");
    assert_eq!(back, (Some(0), Some(count)));
}
