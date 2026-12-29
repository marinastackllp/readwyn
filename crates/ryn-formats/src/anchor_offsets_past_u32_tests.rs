use super::*;

fn short_chapter() -> ChapterText {
    ChapterText::parse("<html><body><p>Some words in a short chapter.</p></body></html>")
}

#[test]
fn a_range_past_u32_stays_past_the_chapter() {
    let past = (1usize << 32) + 2;
    for (range, expected) in [(2..5, (2, 5)), (past..past + 3, (u32::MAX, u32::MAX))] {
        let anchor = make_anchor("OEBPS/ch1.xhtml", &short_chapter(), range.clone(), "aaaa");
        assert_eq!((anchor.start, anchor.end), expected, "{range:?}");
    }
}

#[test]
fn a_range_past_u32_is_not_taken_for_a_stored_place() {
    let chapter = short_chapter();
    let quote = chapter.slice(0..4);
    let start = 1usize << 32;
    let anchor = make_anchor("OEBPS/ch1.xhtml", &chapter, start..start + 4, "aaaa");
    assert_eq!(
        place(&chapter, "aaaa", &anchor, &quote),
        Placement::Found(0..4)
    );
}
