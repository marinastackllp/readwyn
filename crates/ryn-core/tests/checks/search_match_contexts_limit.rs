//! `Call::MatchContexts` (`Level::Guest`) gives the server a list of matches from the
//! client. A forged match from 0 to `u32::MAX` must not copy the whole chapter into the
//! reply, once for each entry: a small request would make a reply of many gigabytes.

#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::*;
use ryn_api::{BookId, BookMatch};
use support::Env;

const PIRANESI: BookId = BookId(7);

/// The longest match text that a safe server gives back for one match. A real query of
/// the find bar is far shorter.
const MAX_MATCH_TEXT: usize = 1024;

/// The number of forged matches in the request (about 90 KB of JSON on the wire).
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
    // An error (for example "too many matches" or "not a match") is safe.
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
