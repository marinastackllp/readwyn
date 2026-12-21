use super::*;
use crate::{RunStyle, StyledRun};

fn run(text: &str, start: u32) -> Inline {
    Inline::Text(StyledRun {
        text: text.into(),
        start,
        style: RunStyle::default(),
        link: None,
        ..Default::default()
    })
}

fn chapter(inlines: Vec<Inline>) -> RenderChapter {
    RenderChapter {
        index: 0,
        path: "c.xhtml".into(),
        blocks: vec![RenderBlock::Text(TextBlock {
            inlines,
            ..TextBlock::default()
        })],
        highlights: Vec::new(),
        length: 2,
        ..Default::default()
    }
}

#[test]
fn the_text_of_a_range_skips_the_characters_of_a_run_past_the_last_offset() {
    let chapter = chapter(vec![run("ab", u32::MAX)]);
    assert_eq!(range_text(&chapter, 0..1), "");
    assert_eq!(range_text(&chapter, u32::MAX - 1..u32::MAX), "");
}

#[test]
fn a_paragraph_keeps_only_the_characters_of_a_run_up_to_the_last_offset() {
    let chapter = chapter(vec![run("ab", u32::MAX)]);
    assert_eq!(
        paragraph_at(&chapter, u32::MAX),
        Some(("a".to_owned(), vec![u32::MAX]))
    );
}

#[test]
fn a_line_break_after_the_last_offset_has_no_place_in_the_paragraph() {
    let chapter = chapter(vec![run("a", u32::MAX), Inline::LineBreak]);
    assert_eq!(
        paragraph_at(&chapter, u32::MAX),
        Some(("a".to_owned(), vec![u32::MAX]))
    );
}

#[test]
fn a_range_that_ends_at_the_last_offset_has_no_canonical_range() {
    assert_eq!(canonical_range(&[u32::MAX], 0, 1), None);
    assert_eq!(
        canonical_range(&[u32::MAX - 1], 0, 1),
        Some(u32::MAX - 1..u32::MAX)
    );
}
