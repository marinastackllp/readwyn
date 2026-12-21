//! Find in the book finds words that the page shows when a kanji of them has a ruby reading
//! (furigana): the search reads the shown text, without the hidden readings between the
//! shown characters.

#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::*;
use ryn_fixtures::books::{self, BookSpec};
use support::Env;

#[test]
fn find_finds_words_with_furigana_as_the_page_shows_them() {
    let env = Env::new();
    let lib = env.core.create_library("Home").unwrap().id;
    let mut spec = BookSpec::new("東京の朝", "Anna Berg");
    spec.language = "ja".to_owned();
    spec.markup = true;
    spec.chapters = vec![vec![
        "朝、私は<ruby>東京<rt>とうきょう</rt></ruby>へ<ruby>行<rt>い</rt></ruby>きました。"
            .to_owned(),
    ]];
    let path = env.file("tokyo.epub", &books::epub(&spec));
    let report = env.core.add_books(&lib, &[path]).unwrap();
    let book = report.added[0];

    env.core.open_reader(&lib, book).unwrap();
    let chapter = env.core.reader_chapter(&lib, book, 0).unwrap();
    let shown = ryn_api::reading_place::range_text(&chapter, 0..u32::MAX);
    assert!(
        shown.contains("東京へ行きました"),
        "precondition: the page shows the sentence without its readings: {shown:?}"
    );
    let found = env
        .core
        .search_book(&lib, book, "東京へ行きました")
        .unwrap();
    let only_word = env.core.search_book(&lib, book, "行きました").unwrap();
    env.core.close_reader(&lib, book).unwrap();
    assert_eq!(
        found.matches.len(),
        1,
        "Find does not find \"東京へ行きました\", which the page shows: the search reads the \
         readings of the ruby (rt) between the characters"
    );
    assert_eq!(
        only_word.matches.len(),
        1,
        "Find does not find \"行きました\", which the page shows"
    );
}
