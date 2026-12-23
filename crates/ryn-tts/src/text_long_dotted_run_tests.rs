//! The sentences of a long paragraph take linear time:
//!
//! - A long run of text without a space, with a full stop every few characters ("a.b.c.…",
//!   a long dotted code): the check of an abbreviation before a full stop runs only for a
//!   stop that a space follows.
//! - A note mark after each letter ("a[1]a[1]…").

use ryn_api::{BlockRole, Inline, RenderBlock, RenderChapter, RunStyle, StyledRun, TextBlock};

use super::*;

use std::sync::mpsc;
use std::time::Duration;

/// The sentences of a chapter of one paragraph of `text`, which must come in 10 s.
fn sentences_in_time(text: String) -> Vec<Sentence> {
    let start: String = text.chars().take(8).collect();
    let chars = text.chars().count();
    let chapter = RenderChapter {
        index: 0,
        path: "c0.xhtml".to_owned(),
        blocks: vec![RenderBlock::Text(TextBlock {
            role: BlockRole::Paragraph,
            inlines: vec![Inline::Text(StyledRun {
                text,
                start: 0,
                style: RunStyle::default(),
                link: None,
                ..Default::default()
            })],
            ..TextBlock::default()
        })],
        highlights: Vec::new(),
        length: chars as u32,
        ..Default::default()
    };

    let (tx, rx) = mpsc::channel();
    std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(move || {
            let _ = tx.send(chapter_sentences(&chapter));
        })
        .expect("the thread starts");
    rx.recv_timeout(Duration::from_secs(10))
        .unwrap_or_else(|_| {
            panic!(
                "the sentences of a paragraph of {chars} characters (`{start}…`) did not end in 10 s"
            )
        })
}

#[test]
fn sentences_of_a_long_dotted_run_end_in_time() {
    let sentences = sentences_in_time("a.".repeat(150_000));
    assert!(
        !sentences.is_empty(),
        "the paragraph gives sentences to speak"
    );
}

#[test]
fn sentences_of_a_paragraph_full_of_note_marks_end_in_time() {
    let sentences = sentences_in_time("a[1][2]".repeat(200_000));
    let letters: usize = sentences.iter().map(|s| s.text.len()).sum();
    assert_eq!(letters, 200_000);
    assert!(sentences.iter().all(|s| !s.text.contains('[')));
}
