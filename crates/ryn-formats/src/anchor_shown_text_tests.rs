//! A highlight over text that the markup hides (an element with the attribute `hidden`, the
//! readings of ruby)
//! stores its shown text, and the placement rules find it again: rule 1 in the same EPUB,
//! rule 2 in another edition.

use super::*;

fn chapter() -> ChapterText {
    ChapterText::parse(
        "<html><body><p>The keeper climbed the stairs at dusk.</p>\
         <div hidden=\"hidden\"><p>The secret footnote about the old lens.</p></div>\
         <p>He lit the lamp and watched the ships.</p>\
         <p>朝、私は<ruby>東京<rt>とうきょう</rt></ruby>へ<ruby>行<rt>い</rt></ruby>きました。</p>\
         </body></html>",
    )
}

/// The canonical range from the first character of `from` to the end of `to`.
fn range_of(chapter: &ChapterText, from: &str, to: &str) -> Range<usize> {
    let text = chapter.text();
    let chars = |byte: usize| text[..byte].chars().count();
    let start = text.find(from).expect("the first word is in the chapter");
    let end = text.find(to).expect("the last word is in the chapter") + to.len();
    chars(start)..chars(end)
}

#[test]
fn a_highlight_over_a_hidden_footnote_stores_the_shown_text_and_places_again() {
    let chapter = chapter();
    let range = range_of(&chapter, "climbed", "watched");
    let text = chapter.shown_slice(range.clone());
    assert_eq!(
        text,
        "climbed the stairs at dusk. He lit the lamp and watched"
    );
    let anchor = make_anchor("c.xhtml", &chapter, range.clone(), "first");
    assert_eq!(
        place(&chapter, "first", &anchor, &text),
        Placement::Stored(range.clone())
    );
    assert_eq!(
        place(&chapter, "other", &anchor, &text),
        Placement::Found(range)
    );
}

#[test]
fn a_highlight_over_ruby_stores_the_words_without_their_readings_and_places_again() {
    let chapter = chapter();
    let range = range_of(&chapter, "東京", "きました");
    let text = chapter.shown_slice(range.clone());
    assert_eq!(text, "東京へ行きました");
    let anchor = make_anchor("c.xhtml", &chapter, range.clone(), "first");
    assert!(
        anchor.before.ends_with("the ships. 朝、私は"),
        "{:?}",
        anchor.before
    );
    assert!(!anchor.before.contains("とうきょう"));
    assert_eq!(
        place(&chapter, "first", &anchor, &text),
        Placement::Stored(range.clone())
    );
    assert_eq!(
        place(&chapter, "other", &anchor, &text),
        Placement::Found(range)
    );
}

#[test]
fn the_context_of_an_anchor_leaves_out_the_hidden_text() {
    let chapter = chapter();
    let range = range_of(&chapter, "He", "lamp");
    let anchor = make_anchor("c.xhtml", &chapter, range, "first");
    assert_eq!(anchor.before, "per climbed the stairs at dusk. ");
    let range = range_of(&chapter, "The keeper", "dusk.");
    let anchor = make_anchor("c.xhtml", &chapter, range, "first");
    assert_eq!(anchor.after, " He lit the lamp and watched the");
}

#[test]
fn a_highlight_of_an_older_version_with_the_hidden_text_still_places() {
    let chapter = chapter();
    let range = range_of(&chapter, "climbed", "watched");
    // The text and the context as the canonical text has them.
    let text = chapter.slice(range.clone());
    let mut anchor = make_anchor("c.xhtml", &chapter, range.clone(), "first");
    anchor.after = chapter.slice(range.end..range.end + ANCHOR_CONTEXT);
    assert_eq!(
        place(&chapter, "first", &anchor, &text),
        Placement::Stored(range.clone())
    );
    assert_eq!(
        place(&chapter, "other", &anchor, &text),
        Placement::Found(range)
    );
}
