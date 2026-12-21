//! "Search highlights and notes" matches by the rules of Find in the book: an invisible
//! character inside a word (a soft hyphen) is no character for a match.

#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::*;
use ryn_api::{HighlightColor, NewHighlight};
use ryn_fixtures::books::{self, BookSpec};
use support::Env;

#[test]
fn search_highlights_finds_a_highlight_of_a_word_with_soft_hyphens() {
    let env = Env::new();
    let lib = env.core.create_library("Home").unwrap().id;

    // A book hyphenated by its publisher: each long word has soft hyphens (U+00AD,
    // `&shy;`). The page shows "wonderful".
    let mut spec = BookSpec::new("The Day", "Ada Writer");
    spec.chapters = vec![vec![
        "It was a won\u{AD}der\u{AD}ful day by the sea, and we stayed until dark.".to_owned(),
    ]];
    let path = env.file("day.epub", &books::epub(&spec));
    let report = env.core.add_books(&lib, &[path]).unwrap();
    assert!(report.review.is_empty(), "{report:?}");
    let book = report.added[0];

    // The user selects "wonderful" in the reader and highlights it.
    let reader = env.core.open_reader(&lib, book).unwrap();
    let file = env.core.book_file(&lib, book).unwrap();
    let text_of_book = ryn_formats::BookText::open(&file).unwrap();
    let (chapter, start, end) = reader
        .chapters
        .iter()
        .enumerate()
        .find_map(|(index, name)| {
            let text = text_of_book.chapter(name)?.text();
            let won = text.find("won")?;
            let ful = won + text[won..].find("ful")? + "ful".len();
            Some((
                index as u32,
                text[..won].chars().count() as u32,
                text[..ful].chars().count() as u32,
            ))
        })
        .expect("the book has the word");
    env.core
        .create_highlight(
            &lib,
            book,
            &NewHighlight {
                chapter,
                start,
                end,
                color: HighlightColor::Yellow,
                note: None,
            },
        )
        .unwrap();
    // Find in the book finds "wonderful" there (docs/reading/search.md, rule 7).
    assert!(
        !env.core
            .search_book(&lib, book, "wonderful")
            .unwrap()
            .matches
            .is_empty(),
        "Find in the book finds the word"
    );
    env.core.close_reader(&lib, book).unwrap();

    // The Notebook: "Search highlights and notes" finds the highlights by the matching
    // rules of Find in the book.
    let hits = env.core.search_highlights(&lib, "wonderful").unwrap();
    assert!(
        hits.iter()
            .any(|h| h.book == book && !h.annotations.is_empty()),
        "\"Search highlights and notes\" does not find the highlight \"wonderful\": the \
         highlight holds the soft hyphens of the page text"
    );
}
