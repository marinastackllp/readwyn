#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::*;
use ryn_api::{BookId, HighlightColor, LibraryId, NewHighlight};
use ryn_fixtures::books::{self, BookSpec};
use support::Env;

fn highlight_the_word(env: &Env, sentence: &str, word: &str) -> (LibraryId, BookId) {
    let lib = env.core.create_library("Home").unwrap().id;

    let mut spec = BookSpec::new("The Day", "Ada Writer");
    spec.chapters = vec![vec![sentence.to_owned()]];
    let path = env.file("day.epub", &books::epub(&spec));
    let report = env.core.add_books(&lib, &[path]).unwrap();
    assert!(report.review.is_empty(), "{report:?}");
    let book = report.added[0];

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
    assert!(
        !env.core
            .search_book(&lib, book, word)
            .unwrap()
            .matches
            .is_empty(),
        "Find in the book finds the word"
    );
    env.core.close_reader(&lib, book).unwrap();
    (lib, book)
}

#[test]
fn search_highlights_finds_a_highlight_of_a_word_with_soft_hyphens() {
    let env = Env::new();
    let (lib, book) = highlight_the_word(
        &env,
        "It was a won\u{AD}der\u{AD}ful day by the sea, and we stayed until dark.",
        "wonderful",
    );

    let hits = env.core.search_highlights(&lib, "wonderful").unwrap();
    assert!(
        hits.iter()
            .any(|h| h.book == book && !h.annotations.is_empty()),
        "\"Search highlights and notes\" does not find the highlight \"wonderful\": the \
         highlight holds the soft hyphens of the page text"
    );
}

#[test]
fn a_query_with_soft_hyphens_finds_a_highlight_of_exactly_its_word() {
    let env = Env::new();
    let (lib, book) = highlight_the_word(&env, "It was a wonderful day by the sea.", "wonderful");
    let hits = env
        .core
        .search_highlights(&lib, "won\u{AD}der\u{AD}ful")
        .unwrap();
    let books: Vec<BookId> = hits.iter().map(|h| h.book).collect();
    assert_eq!(books, [book]);
}

#[test]
fn a_query_with_an_accent_apart_finds_a_highlight_of_exactly_its_word() {
    let env = Env::new();
    let (lib, book) = highlight_the_word(&env, "It was a wondérful day by the sea.", "wondérful");
    let hits = env
        .core
        .search_highlights(&lib, "wonde\u{301}rful")
        .unwrap();
    let books: Vec<BookId> = hits.iter().map(|h| h.book).collect();
    assert_eq!(books, [book]);
}
