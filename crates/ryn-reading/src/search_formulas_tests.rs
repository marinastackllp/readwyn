// Tests of `crates/ryn-reading/src/search.rs`: the context of a match of Find in the book
// speaks each formula with the words that the reader speaks for it, not with the text of
// its MathML (`docs/engine/maths.md`).

use ryn_reader::ReaderDoc;

use super::*;

/// The sample book of `ryn_fixtures::structure`, open in the reader. Its third chapter
/// has the display formula (a+b)/2, then "A simpler rule, x+1, counts the extra hour".
fn keeper() -> (tempfile::TempDir, ReaderDoc) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("keeper.epub");
    std::fs::write(&path, ryn_fixtures::structure::epub()).unwrap();
    let images = dir.path().join("images");
    std::fs::create_dir_all(&images).unwrap();
    let doc = ReaderDoc::open(&path, &images).unwrap();
    (dir, doc)
}

fn context_of(doc: &ReaderDoc, query: &str) -> MatchContext {
    let found = search_doc(doc, query);
    assert_eq!(found.matches.len(), 1, "{query}");
    contexts_in_doc(doc, &found.matches).unwrap().remove(0)
}

#[test]
fn a_formula_before_a_match_is_its_spoken_words() {
    let (_dir, doc) = keeper();
    let context = context_of(&doc, "extra hour");
    assert_eq!(context.text, "extra hour");
    assert!(
        context
            .before
            .ends_with("A simpler rule, x plus 1, counts the "),
        "{:?}",
        context.before
    );
    assert!(!context.before.contains("x+1"), "{:?}", context.before);
    assert!(!context.before.contains("a+b2"), "{:?}", context.before);
}

#[test]
fn a_formula_after_a_match_is_its_spoken_words() {
    let (_dir, doc) = keeper();
    let context = context_of(&doc, "simpler rule");
    assert_eq!(context.text, "simpler rule");
    assert!(
        context
            .after
            .starts_with(", x plus 1, counts the extra hour"),
        "{:?}",
        context.after
    );
    // The display formula before the match is a block of its own: the context stays in the
    // paragraph of the match.
    assert_eq!(context.before, "A ");
}

/// The context of a match stays in its block: no text of the block before or after it, and
/// no "…" at the edge of the block.
#[test]
fn the_context_of_a_match_stays_in_its_block() {
    let (_dir, doc) = keeper();
    let context = context_of(&doc, "extra hour");
    assert_eq!(context.before, "A simpler rule, x plus 1, counts the ");
    assert_eq!(context.after, " of a winter night.");
    let context = context_of(&doc, "simpler rule");
    assert!(!context.before.contains("fraction"), "{:?}", context.before);
}

/// A block that is longer than the context on a side is cut there with "…", as before.
#[test]
fn a_long_block_is_cut_with_an_ellipsis() {
    let (_dir, doc) = keeper();
    let context = context_of(&doc, "kilometres");
    assert!(context.before.starts_with('…'), "{:?}", context.before);
    assert_eq!(context.after, ".");
}

#[test]
fn a_formula_with_a_description_is_its_description() {
    let (_dir, doc) = keeper();
    // `alttext="d equals 3.57 times the square root of h"`: 40 characters, so the context
    // of 40 characters starts after its first word.
    let context = context_of(&doc, "kilometres");
    assert!(
        context
            .before
            .ends_with("…equals 3.57 times the square root of h "),
        "{:?}",
        context.before
    );
    assert!(!context.before.contains("3.57h"), "{:?}", context.before);
}

#[test]
fn the_place_of_a_match_does_not_move_with_the_words_of_a_formula() {
    let (_dir, doc) = keeper();
    let found = search_doc(&doc, "extra hour");
    let m = found.matches[0];
    let chapter = doc.chapter_text(m.chapter as usize).unwrap();
    // The match is on the canonical text, where the formula is "x+1".
    assert_eq!(
        chapter.slice(m.start as usize..m.end as usize),
        "extra hour"
    );
    let total: usize = (0..doc.chapters().len())
        .map(|i| doc.chapter_text(i).map_or(0, |t| t.len()) + 1)
        .sum();
    let before: usize = (0..m.chapter as usize)
        .map(|i| doc.chapter_text(i).map_or(0, |t| t.len()) + 1)
        .sum();
    let percent = ((before + m.start as usize) as f64 * 100.0 / total as f64) as f32;
    let context = contexts_in_doc(&doc, &[m]).unwrap().remove(0);
    assert_eq!(context.percent, percent);
}
