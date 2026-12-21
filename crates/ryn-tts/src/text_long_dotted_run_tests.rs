//! The sentences of a paragraph with a long run of text without a space, with a full stop
//! every few characters ("a.b.c.…", a long dotted code), take linear time: the check of
//! an abbreviation before a full stop runs only for a stop that a space follows.

use ryn_api::{BlockRole, Inline, RenderBlock, RenderChapter, RunStyle, StyledRun, TextBlock};

use super::*;

use std::sync::mpsc;
use std::time::Duration;

/// The characters of the paragraph: `a.` repeated, without a space.
const CHARS: usize = 300_000;

#[test]
fn sentences_of_a_long_dotted_run_end_in_time() {
    let text = "a.".repeat(CHARS / 2);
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
        length: CHARS as u32,
        ..Default::default()
    };

    let (tx, rx) = mpsc::channel();
    std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(move || {
            let _ = tx.send(chapter_sentences(&chapter).len());
        })
        .expect("the thread starts");
    let sentences = rx
        .recv_timeout(Duration::from_secs(10))
        .unwrap_or_else(|_| {
            panic!(
                "the sentences of a paragraph of {CHARS} characters (`a.` repeated, no space) \
             did not end in 10 s"
            )
        });
    assert!(sentences > 0, "the paragraph gives sentences to speak");
}
