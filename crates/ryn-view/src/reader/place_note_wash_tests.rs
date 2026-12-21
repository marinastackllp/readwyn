//! The wash of the note that "Go to the note" reached (`ReaderFootnoteEnd.dc.html`,
//! `.fnote.go`): the accent wash on the block of the printed note, until the page turns,
//! the reader jumps, or a click on the page.

use super::*;
use ryn_api::{Inline, ReaderBook, RenderBlock, RenderChapter, RunStyle, StyledRun, TextBlock};
use std::sync::Arc;

fn block(text: &str, start: u32) -> RenderBlock {
    RenderBlock::Text(TextBlock {
        scale: 1.0,
        marker: (start > 0).then(|| "1".to_owned()),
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

/// A paragraph (0..40), the rule of the notes at 41, and the note "The tide tables came
/// from the harbour office." (43..88).
fn model() -> ReaderModel {
    let book = ReaderBook {
        book: BookId(7),
        title: "A book".into(),
        chapters: vec!["c0.xhtml".into()],
        chapter_lengths: vec![90],
        toc: vec![],
        position: None,
        language: None,
        bookmarks: vec![],
        opened_from_device: None,
    };
    let mut model = ReaderModel::new(
        Source::Library(LibraryId("a".into())),
        book,
        ReaderSettings::default(),
    );
    model.pages.chapters.insert(
        0,
        Arc::new(RenderChapter {
            index: 0,
            path: "c0.xhtml".into(),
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
        }),
    );
    model
}

#[test]
fn go_to_the_note_washes_the_note_until_a_turn_or_a_jump() {
    let mut model = model();
    model.go_to(0, 43);
    model.wash_note(0, 43);
    assert_eq!(model.place.note_wash, Some((0, 43..88)));
    // A turn of the page ends the wash.
    model.begin_turn(
        SpreadRef {
            chapter: 0,
            page: 1,
        },
        Direction::Forward,
        Instant::now(),
    );
    assert_eq!(model.place.note_wash, None);
    // A caret inside the note washes the whole note.
    model.wash_note(0, 60);
    assert_eq!(model.place.note_wash, Some((0, 43..88)));
    // A jump ends it.
    model.go_to(0, 0);
    assert_eq!(model.place.note_wash, None);
    // No text block holds the place of the rule: nothing is washed.
    model.wash_note(0, 41);
    assert_eq!(model.place.note_wash, None);
}
