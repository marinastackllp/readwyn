//! The offsets of an anchor are `u32`. A range past `u32` must not wrap into the chapter.

use super::*;

fn short_chapter() -> ChapterText {
    ChapterText::parse("<html><body><p>Some words in a short chapter.</p></body></html>")
}

#[test]
fn a_range_past_u32_stays_past_the_chapter() {
    let start = (1usize << 32) + 2;
    let anchor = make_anchor(
        "OEBPS/ch1.xhtml",
        &short_chapter(),
        start..start + 3,
        "aaaa",
    );
    assert_eq!((anchor.start, anchor.end), (u32::MAX, u32::MAX));
}

#[test]
fn a_range_inside_u32_keeps_its_offsets() {
    let anchor = make_anchor("OEBPS/ch1.xhtml", &short_chapter(), 2..5, "aaaa");
    assert_eq!((anchor.start, anchor.end), (2, 5));
}

#[test]
fn a_range_past_u32_is_not_taken_for_a_stored_place() {
    let chapter = short_chapter();
    let quote = chapter.slice(0..4);
    let start = 1usize << 32;
    let anchor = make_anchor("OEBPS/ch1.xhtml", &chapter, start..start + 4, "aaaa");
    // Wrapped offsets are 0..4, which hold the quote and would count as the stored place.
    assert_eq!(
        place(&chapter, "aaaa", &anchor, &quote),
        Placement::Found(0..4)
    );
}
