//! The caret of "Go to the note" (`ReaderFootnoteEnd.dc.html`): the first character of the
//! text of the printed note, also when its `aside` starts before it.

use super::*;
use ryn_api::{Inline, RenderBlock, RenderChapter, RunStyle, StyledRun, TextBlock};

fn block(text: &str, start: u32) -> RenderBlock {
    RenderBlock::Text(TextBlock {
        scale: 1.0,
        inlines: vec![Inline::Text(StyledRun {
            text: text.into(),
            start,
            style: RunStyle {
                scale: 1.0,
                ..RunStyle::default()
            },
            ..StyledRun::default()
        })],
        ..TextBlock::default()
    })
}

fn chapter() -> RenderChapter {
    RenderChapter {
        index: 0,
        path: "c.xhtml".into(),
        blocks: vec![
            block("The keeper checked them every morning 1.", 0),
            RenderBlock::Rule {
                offset: 41,
                width: None,
                space: None,
            },
            block("The tide tables came from the harbour office.", 43),
        ],
        length: 90,
        ..RenderChapter::default()
    }
}

#[test]
fn the_caret_of_go_to_the_note_is_at_the_first_character_of_the_note() {
    let chapter = chapter();
    assert_eq!(
        text_start_at(&chapter, 41),
        43,
        "after the start of the aside"
    );
    assert_eq!(text_start_at(&chapter, 43), 43, "at the text");
    assert_eq!(text_start_at(&chapter, 0), 0);
    assert_eq!(text_start_at(&chapter, 89), 89, "no text after the place");
}
