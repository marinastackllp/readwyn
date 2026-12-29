use ryn_api::{BlockRole, Inline, RenderBlock, RenderChapter, StyledRun, TextBlock};
use ryn_test_rules::cpu::assert_linear;

use super::*;

fn paragraph_of(text: String) -> RenderChapter {
    RenderChapter {
        length: text.chars().count() as u32,
        blocks: vec![RenderBlock::Text(TextBlock {
            role: BlockRole::Paragraph,
            inlines: vec![Inline::Text(StyledRun {
                text,
                ..Default::default()
            })],
            ..TextBlock::default()
        })],
        ..Default::default()
    }
}

fn spoken(chapter: &RenderChapter) -> String {
    chapter_sentences(chapter)
        .into_iter()
        .map(|sentence| sentence.text)
        .collect()
}

#[test]
fn sentences_of_a_long_dotted_run_end_in_time() {
    assert_linear(
        "the sentences of a run of letters with stops",
        2_000,
        |letters| (letters, paragraph_of("a.".repeat(letters))),
        |(letters, chapter)| assert_eq!(spoken(&chapter), "a.".repeat(letters)),
    );
}

#[test]
fn sentences_of_a_paragraph_full_of_note_marks_end_in_time() {
    assert_linear(
        "the sentences of a paragraph full of note marks",
        1_000,
        |letters| (letters, paragraph_of("a[1][2]".repeat(letters))),
        |(letters, chapter)| assert_eq!(spoken(&chapter), "a".repeat(letters)),
    );
}
