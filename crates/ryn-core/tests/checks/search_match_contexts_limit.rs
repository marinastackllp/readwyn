#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::*;
use ryn_api::{BookId, BookMatch};
use support::Env;

const PIRANESI: BookId = BookId(7);

const MAX_MATCH_TEXT: usize = 1024;

const FORGED: usize = 2000;

#[test]
fn sec_match_contexts_does_not_copy_a_whole_chapter_for_each_forged_match() {
    let env = Env::new();
    let lib = env.imported();
    let book = env.core.open_reader(&lib, PIRANESI).unwrap();
    let (chapter, &length) = book
        .chapter_lengths
        .iter()
        .enumerate()
        .max_by_key(|(_, len)| **len)
        .unwrap();
    assert!(
        length as usize > 2 * MAX_MATCH_TEXT,
        "the fixture chapter is too short for the test: {length} characters"
    );
    let forged = vec![
        BookMatch {
            chapter: chapter as u32,
            start: 0,
            end: u32::MAX,
        };
        FORGED
    ];
    let Ok(contexts) = env.core.match_contexts(&lib, PIRANESI, &forged) else {
        return;
    };
    let longest = contexts
        .iter()
        .map(|c| c.text.chars().count())
        .max()
        .unwrap_or(0);
    let total: usize = contexts
        .iter()
        .map(|c| c.before.len() + c.text.len() + c.after.len())
        .sum();
    assert!(
        longest <= MAX_MATCH_TEXT,
        "one forged match of {FORGED} gave back {longest} characters of match text (the \
         whole chapter of {length} characters); the reply of all of them is {total} bytes, \
         so 1,000,000 forged matches on a large chapter run the server out of memory"
    );
}
