use std::time::Duration;

use ryn_formats::ChapterText;

const COUNT: usize = 10_000;

#[test]
fn sec_unmatched_end_tags_do_not_make_the_chapter_walk_quadratic() {
    let html = format!(
        "<html><body>{}a{}</body></html>",
        "<span>".repeat(COUNT),
        "</x>".repeat(COUNT)
    );
    let text = ryn_test_rules::cpu::within(
        Duration::from_millis(500),
        "ChapterText::parse_for_reading of 10,000 open spans and 10,000 unmatched end tags",
        move || ChapterText::parse_for_reading(&html).text(),
    );
    assert_eq!(text, "a");
}
