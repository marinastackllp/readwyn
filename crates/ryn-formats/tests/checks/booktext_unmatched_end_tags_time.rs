use std::time::Duration;

use ryn_formats::ChapterText;

const COUNT: usize = 300_000;

#[test]
fn sec_unmatched_end_tags_do_not_make_the_chapter_walk_quadratic() {
    let mut html = String::with_capacity(COUNT * 11 + 64);
    html.push_str("<html><body>");
    for _ in 0..COUNT {
        html.push_str("<span>");
    }
    html.push('a');
    for _ in 0..COUNT {
        html.push_str("</x>");
    }
    html.push_str("</body></html>");

    let len = ryn_test_rules::cpu::within(
        Duration::from_secs(10),
        "ChapterText::parse_for_reading of open spans and unmatched end tags",
        move || ChapterText::parse_for_reading(&html).len(),
    );
    assert_eq!(len, 1, "the chapter text is the one letter");
}
