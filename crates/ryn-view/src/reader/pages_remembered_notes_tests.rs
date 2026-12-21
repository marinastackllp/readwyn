//! The remembered page counts of a book come back when the book opens again. A note that
//! was added outside the reader (the Notebook, the Highlights tab, a sync) takes room in
//! its line (`layout::NOTE_MARK_ROOM`): the counting checks each remembered chapter once
//! and counts a chapter with other notes again.

use super::*;
use crate::reader::layout::Spacing;
use crate::reader::layout::tests::{FakeMeasure, paragraph};
use ryn_api::{
    HighlightColor, PlacedHighlight, ReaderBook, ReaderSettings, RenderBlock, RenderChapter,
};
use std::time::Duration;

/// Four one-line paragraphs of four words: one page of four lines with the
/// `FakeMeasure` (5 px a character, 20 characters a line, 4 lines a page).
const WORDS: &str = "word word word word";
const CHAPTERS: u32 = 3;
const LENGTH: u32 = 80;

fn book() -> ReaderBook {
    ReaderBook {
        opened_from_device: None,
        book: BookId(4_242_031),
        title: "A book with notes".into(),
        chapters: (0..CHAPTERS).map(|c| format!("c{c}.xhtml")).collect(),
        chapter_lengths: vec![LENGTH; CHAPTERS as usize],
        toc: vec![],
        position: None,
        language: None,
        bookmarks: vec![],
    }
}

fn open() -> ReaderModel {
    ReaderModel::new(
        Source::Library(LibraryId("remembered-notes".into())),
        book(),
        ReaderSettings::default(),
    )
}

/// The layout key of the `FakeMeasure` config of the layout tests: 100 × 60 px, 10 px
/// text, 1.5 lines.
fn key() -> LayoutKey {
    LayoutKey {
        width: 100.0,
        height: 60.0,
        family: "Literata",
        font_size: 10.0,
        line_spacing: 1.5,
        spacing: Spacing {
            letter: 0.0,
            word: 0.0,
        },
        fonts: 0,
    }
}

fn config() -> LayoutConfig {
    LayoutConfig {
        width: 100.0,
        height: 60.0,
        font_size: 10.0,
        line_spacing: 1.5,
        hyphenate: false,
    }
}

/// Chapter `index`, as the core renders it. With `notes`, each paragraph has a highlight
/// with a note on its first word.
fn chapter(index: u32, notes: bool) -> RenderChapter {
    let blocks = (0..4u32)
        .map(|i| RenderBlock::Text(paragraph(WORDS, i * 20)))
        .collect();
    let highlights = if notes {
        (0..4u32)
            .map(|i| PlacedHighlight {
                id: format!("h{i}"),
                start: i * 20,
                end: i * 20 + 4,
                color: HighlightColor::Yellow,
                note: Some("A note from the Notebook.".into()),
            })
            .collect()
    } else {
        Vec::new()
    };
    RenderChapter {
        index,
        path: format!("c{index}.xhtml"),
        blocks,
        highlights,
        length: LENGTH,
        ..Default::default()
    }
}

#[test]
fn a_note_added_outside_the_reader_changes_the_page_count() {
    // First reading: the reader counts the pages of every chapter, and remembers them.
    let mut first = open();
    first.use_layout_key(key());
    for c in 0..CHAPTERS {
        first.apply_chapter(c, true, chapter(c, false), 1);
        first.lay_out(c, Need::All, None, &FakeMeasure);
    }
    assert_eq!(first.page_counts(), vec![Some(1); CHAPTERS as usize]);

    // The reader closes. In the Notebook, the user adds notes to the highlights of the
    // last chapter. The core now renders that chapter with its notes.
    let now = |c: u32| chapter(c, c == 2);
    let truth: Vec<Option<usize>> = (0..CHAPTERS)
        .map(|c| {
            Some(
                layout::paginate(&now(c), &config(), &FakeMeasure)
                    .pages
                    .len(),
            )
        })
        .collect();
    assert_eq!(
        truth,
        vec![Some(1), Some(1), Some(2)],
        "setup: the note marks push the last chapter onto a second page"
    );

    // The book opens again at its start. The reader lays out the chapters near the
    // spread, and then counts the pages between frames until nothing is left to count,
    // as `ReaderView::paginate_slice` does.
    let mut again = open();
    again.use_layout_key(key());
    for c in 0..=1 {
        again.apply_chapter(c, false, now(c), 1);
        again.lay_out(c, Need::All, None, &FakeMeasure);
    }
    let mut read = 1;
    for _ in 0..50 {
        for c in again.chapters_to_count(4, false) {
            if again.begin_chapter(c).is_some() {
                read += 1;
                again.apply_chapter(c, true, now(c), read);
            }
        }
        let Some(c) = again.next_count_chapter(false) else {
            break;
        };
        let deadline = Instant::now() + Duration::from_secs(30);
        again.lay_out(c, Need::All, Some(deadline), &FakeMeasure);
    }

    assert_eq!(
        again.page_counts(),
        truth,
        "the reader shows the page count of the chapter from before the note: the \
         remembered counts are reused although the note marks changed the layout"
    );
    assert_eq!(
        again.page_total(),
        Some(4),
        "\"p. N of 3\": the total of the book misses the page that the notes added"
    );
}
