//! "Show in book" of a highlight that a merge of duplicates moved to the kept book opens
//! the reader where the reader shows the highlight, not at the offset of the other file
//! (`docs/features.md` row 10; `docs/storage.md`, "Highlight anchors").

#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::*;
use ryn_api::health::{AddAction, AddChoice, BookMerge};
use ryn_api::{BookId, HighlightColor, LibraryId, NewHighlight};
use ryn_fixtures::books::{self, BookSpec};
use support::Env;

const P1: &str =
    "The harbour lay quiet under a grey sky, and the boats waited for the tide to turn.";
const P2: &str =
    "Old Tomas mended his nets by the window and spoke of the winter when the river froze.";
const P3: &str =
    "Nobody in the village believed him, yet every child came to hear the story again.";
const PHRASE: &str = "spoke of the winter when the river froze";

fn spec(title: &str, preface: usize) -> BookSpec {
    let mut spec = BookSpec::new(title, "Anna Berg");
    let mut first: Vec<String> = (0..preface)
        .map(|i| {
            format!(
                "A note on this edition, part {i}: the text follows the first printing, with the spelling made modern."
            )
        })
        .collect();
    first.extend([P1.to_owned(), P2.to_owned(), P3.to_owned()]);
    spec.chapters = vec![
        first,
        vec!["The second chapter tells what the spring brought to the harbour.".to_owned()],
    ];
    spec
}

/// Adds the EPUB of `spec` as a book of its own, also if it waits for the review.
fn add_new(env: &Env, lib: &LibraryId, name: &str, spec: &BookSpec) -> BookId {
    let path = env.file(name, &books::epub(spec));
    let report = env.core.add_books(lib, &[path]).unwrap();
    if let Some(&book) = report.added.first() {
        return book;
    }
    let choices: Vec<AddChoice> = report
        .review
        .iter()
        .map(|m| AddChoice {
            path: m.path.clone(),
            action: AddAction::NewBook,
        })
        .collect();
    let report = env.core.add_reviewed(lib, &choices).unwrap();
    report.added[0]
}

#[test]
fn show_in_book_opens_the_reader_at_a_highlight_that_a_merge_moved() {
    let env = Env::new();
    let lib = env.core.create_library("Home").unwrap().id;
    // The kept edition has a long note on the edition before the same text.
    let kept = add_new(&env, &lib, "kept.epub", &spec("The Harbour", 40));
    let other = add_new(
        &env,
        &lib,
        "other.epub",
        &spec("The Harbour (first printing)", 0),
    );
    assert_ne!(kept, other);

    // A highlight in the other edition, in the middle of a paragraph.
    let reader = env.core.open_reader(&lib, other).unwrap();
    let detail = env.core.book(&lib, other).unwrap();
    let epub = detail.reading_epub().unwrap().path.clone();
    let text = ryn_formats::BookText::open(&epub)
        .unwrap()
        .chapter(&reader.chapters[0])
        .unwrap()
        .text();
    let start = text.find(PHRASE).expect("the phrase is in the chapter");
    let made = env
        .core
        .create_highlight(
            &lib,
            other,
            &NewHighlight {
                chapter: 0,
                start: start as u32,
                end: (start + PHRASE.len()) as u32,
                color: HighlightColor::Yellow,
                note: None,
            },
        )
        .unwrap();
    env.core.close_reader(&lib, other).unwrap();

    env.core
        .merge_duplicates(
            &lib,
            &BookMerge {
                keep: kept,
                others: vec![other],
                files: Vec::new(),
            },
        )
        .unwrap();

    // The reader of the kept book shows the highlight on its words.
    let reader = env.core.open_reader(&lib, kept).unwrap();
    let chapter = env.core.reader_chapter(&lib, kept, 0).unwrap();
    let detail = env.core.book(&lib, kept).unwrap();
    env.core.close_reader(&lib, kept).unwrap();
    let placed = chapter
        .highlights
        .iter()
        .find(|h| h.id == made.id)
        .expect("the placement rules place the moved highlight in the kept book");
    let moved = detail
        .annotations
        .iter()
        .find(|a| a.id == made.id)
        .expect("the kept book has the moved highlight");
    assert!(
        moved.shows_in_book(),
        "the Notebook offers \"Show in book\""
    );

    // "Show in book" of the Notebook: the action of the view opens the reader, and its
    // apply puts the reader at the place of the highlight.
    let (mut book, _, placements) =
        ryn_view::notebook::actions::open_book_at(&env.core, &lib, kept, Some(moved)).unwrap();
    ryn_view::notebook::state::apply_open_at(&mut book, Some(moved), &placements);
    env.core.close_reader(&lib, kept).unwrap();
    let position = book
        .position
        .expect("\"Show in book\" puts the reader at the highlight");
    assert_eq!(position.chapter, reader.chapters[0]);
    let offset = position.offset;
    assert!(
        placed.start <= offset && offset < placed.end,
        "\"Show in book\" opens the reader at offset {offset} of chapter 0, but the reader shows \
         the highlight at {}..{}: the place comes from the stored offset of the other file, not \
         from the placement of the anchor in this file",
        placed.start,
        placed.end
    );
}
