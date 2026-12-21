//! Find in the book through the Backend API: the matches of a query in one book and the
//! context of each match (the reader's find bar). `docs/reading/search.md` gives the rules.

#[path = "../support/mod.rs"]
mod support;

use ryn_api::BookId;
use ryn_api::calls::*;
use support::Env;

const PIRANESI: BookId = BookId(7);

#[test]
fn a_phrase_in_the_open_book_has_its_chapter_its_place_and_its_context() {
    let env = Env::new();
    let lib = env.imported();
    let book = env.core.open_reader(&lib, PIRANESI).unwrap();
    let found = env.core.search_book(&lib, PIRANESI, "TIDE tables").unwrap();
    assert_eq!(found.query, "TIDE tables");
    assert_eq!(found.matches.len(), 1);
    let m = found.matches[0];
    assert_eq!(m.chapter, 0);
    // The offsets are canonical-text offsets of the chapter: the reader marks them.
    assert_eq!(m.end - m.start, "tide tables".chars().count() as u32);
    let contexts = env.core.match_contexts(&lib, PIRANESI, &[m]).unwrap();
    assert_eq!(contexts.len(), 1);
    let c = &contexts[0];
    assert_eq!(c.text, "tide tables");
    assert_eq!(c.chapter_title.as_deref(), Some("The First Hall"));
    assert_eq!(
        c.after, "",
        "the context stays in the list item of the match"
    );
    assert!(c.before.ends_with("The "), "{:?}", c.before);
    assert!(c.percent >= 0.0 && c.percent < 100.0);
    let total: u32 = book.chapter_lengths.iter().sum();
    assert!(c.percent <= m.start as f32 * 100.0 / total as f32 + 0.01);
}

#[test]
fn matches_are_in_reading_order_across_chapters_and_scripts() {
    let env = Env::new();
    let lib = env.imported();
    env.core.open_reader(&lib, PIRANESI).unwrap();
    let hour = env
        .core
        .search_book(&lib, PIRANESI, "high water at the fourth hour")
        .unwrap();
    assert_eq!(hour.matches.len(), 1);
    assert_eq!(hour.matches[0].chapter, 2);
    let contexts = env
        .core
        .match_contexts(&lib, PIRANESI, &hour.matches)
        .unwrap();
    assert_eq!(
        contexts[0].chapter_title.as_deref(),
        Some("Notes on the Tides")
    );
    let tamil = env.core.search_book(&lib, PIRANESI, "ஒரு").unwrap();
    assert_eq!(tamil.matches.len(), 2);
    assert!(tamil.matches[0].start < tamil.matches[1].start);
    let water = env.core.search_book(&lib, PIRANESI, "water").unwrap();
    let places: Vec<(u32, u32)> = water.matches.iter().map(|m| (m.chapter, m.start)).collect();
    let mut sorted = places.clone();
    sorted.sort();
    assert_eq!(places, sorted);
}

#[test]
fn the_context_of_some_matches_is_their_part_of_the_context_of_all() {
    let env = Env::new();
    let lib = env.imported();
    env.core.open_reader(&lib, PIRANESI).unwrap();
    let found = env.core.search_book(&lib, PIRANESI, "the").unwrap();
    assert!(found.matches.len() > 6, "{}", found.matches.len());
    let all = env
        .core
        .match_contexts(&lib, PIRANESI, &found.matches)
        .unwrap();
    assert_eq!(all.len(), found.matches.len());
    let some = env
        .core
        .match_contexts(&lib, PIRANESI, &found.matches[3..6])
        .unwrap();
    assert_eq!(some, all[3..6]);
    assert!(
        env.core
            .match_contexts(&lib, PIRANESI, &[])
            .unwrap()
            .is_empty()
    );
}

#[test]
fn a_query_without_a_match_finds_nothing() {
    let env = Env::new();
    let lib = env.imported();
    env.core.open_reader(&lib, PIRANESI).unwrap();
    assert!(
        env.core
            .search_book(&lib, PIRANESI, "—")
            .unwrap()
            .matches
            .is_empty()
    );
    assert!(
        env.core
            .search_book(&lib, PIRANESI, "xyzzy")
            .unwrap()
            .matches
            .is_empty()
    );
    assert!(
        env.core
            .search_book(&lib, PIRANESI, "")
            .unwrap()
            .matches
            .is_empty()
    );
    let found = env.core.search_book(&lib, PIRANESI, "HAL").unwrap();
    assert!(!found.matches.is_empty());
    let contexts = env
        .core
        .match_contexts(&lib, PIRANESI, &found.matches)
        .unwrap();
    assert!(contexts.iter().all(|c| c.text.to_lowercase() == "hal"));
}

#[test]
fn a_book_that_the_reader_has_not_opened_can_be_searched() {
    let env = Env::new();
    let lib = env.imported();
    let found = env.core.search_book(&lib, PIRANESI, "tide tables").unwrap();
    assert_eq!(found.matches.len(), 1);
    let contexts = env
        .core
        .match_contexts(&lib, PIRANESI, &found.matches)
        .unwrap();
    assert_eq!(contexts[0].text, "tide tables");
}
