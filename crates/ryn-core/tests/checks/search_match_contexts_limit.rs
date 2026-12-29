use crate::support::Env;
use ryn_api::calls::*;
use ryn_api::{BookId, BookMatch};

const PIRANESI: BookId = BookId(7);

const MAX_MATCH_TEXT: usize = 1024;

#[test]
fn sec_match_contexts_does_not_copy_a_whole_chapter_for_each_forged_match() {
    let env = Env::new();
    let lib = env.imported_books(&[PIRANESI]);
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
    let forged = BookMatch {
        chapter: chapter as u32,
        start: 0,
        end: u32::MAX,
    };
    let contexts = env
        .core
        .match_contexts(&lib, PIRANESI, &[forged; 3])
        .unwrap();
    let lengths: Vec<usize> = contexts.iter().map(|c| c.text.chars().count()).collect();
    assert_eq!(
        lengths, [MAX_MATCH_TEXT; 3],
        "each match gives at most {MAX_MATCH_TEXT} of the {length} characters of its chapter, so \
         the reply of many forged matches does not run the server out of memory"
    );
}
