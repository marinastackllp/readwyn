use std::time::Duration;

use ryn_formats::{ChapterText, Placement, make_anchor, place};

const BUDGET: Duration = Duration::from_millis(500);

fn repeated(unit: &str, count: usize) -> ChapterText {
    ChapterText::parse(&format!(
        "<html><body><p>{}</p></body></html>",
        unit.repeat(count)
    ))
}

#[test]
fn fuzz_place_with_many_matches_of_a_short_anchor_finishes_in_time() {
    let edition = repeated("a", 100);
    let anchor = make_anchor("OEBPS/ch1.xhtml", &edition, 0..1, "first");
    assert_eq!(anchor.before, "");
    let chapter = repeated("a", 10_000);
    let placed = ryn_test_rules::cpu::within(
        BUDGET,
        "place of one letter in a chapter of 10,000 equal letters",
        move || place(&chapter, "new", &anchor, "a"),
    );
    assert_eq!(placed, Placement::Found(0..1));
}

#[test]
fn fuzz_place_with_a_long_highlight_in_a_repetitive_chapter_finishes_in_time() {
    let old = repeated("a", 6_000);
    let anchor = make_anchor("OEBPS/ch1.xhtml", &old, 100..5_100, "old");
    let text = "a".repeat(5_000);
    let chapter = repeated("a", 10_000);
    let placed = ryn_test_rules::cpu::within(
        BUDGET,
        "place of 5,000 letters in a chapter of 10,000 equal letters",
        move || place(&chapter, "new", &anchor, &text),
    );
    assert_eq!(placed, Placement::Found(100..5_100));
}

#[test]
fn fuzz_make_anchor_with_an_end_at_the_limit_does_not_panic() {
    let chapter = repeated("word ", 10);
    let anchor = make_anchor("OEBPS/ch1.xhtml", &chapter, 5..usize::MAX, "aaaa");
    assert_eq!((anchor.start, anchor.end), (5, u32::MAX));
    assert_eq!(
        (anchor.before.as_str(), anchor.after.as_str()),
        ("word ", "")
    );
}
