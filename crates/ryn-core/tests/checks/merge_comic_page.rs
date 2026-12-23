//! A merge of two copies of a comic keeps the page where the user stopped, not only its
//! whole percent.

#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::*;
use ryn_api::health::BookMerge;
use ryn_api::{BookId, Format, LibraryId};
use ryn_fixtures::books;
use support::Env;

const PAGES: usize = 30;
/// Page 11. Its progress is 33 %, and 33 % of 30 pages is page 10.
const INDEX: usize = 10;

fn added(env: &Env, lib: &LibraryId, title: &str) -> BookId {
    let path = env.file(
        &format!("{title}.cbz"),
        &books::cbz(title, "Ines Okafor", PAGES),
    );
    let report = env.core.add_books(lib, &[path]).unwrap();
    assert_eq!(report.added.len(), 1, "{report:?}");
    report.added[0]
}

/// The page index where the kept comic opens after the merge, and the page number of its
/// book screen. The user read only the other comic, to [`INDEX`].
fn opened_after_the_merge(files_of_the_other: bool) -> (usize, u32) {
    let env = Env::new();
    let lib = env.core.create_library("Comics").unwrap().id;
    let kept = added(&env, &lib, "Night Tram");
    let other = added(&env, &lib, "Night Tram (digital)");
    let comic = env.core.open_comic(&lib, other).unwrap();
    env.core
        .set_reading_position(&lib, other, &comic.position_of(INDEX))
        .unwrap();
    env.core.close_reader(&lib, other).unwrap();

    let files = if files_of_the_other {
        vec![(Format::Cbz, other)]
    } else {
        Vec::new()
    };
    env.core
        .merge_duplicates(
            &lib,
            &BookMerge {
                keep: kept,
                others: vec![other],
                files,
            },
        )
        .unwrap();

    let comic = env.core.open_comic(&lib, kept).unwrap();
    env.core.close_reader(&lib, kept).unwrap();
    let facts = env.core.book(&lib, kept).unwrap().comic.unwrap();
    (comic.page_of(comic.position.as_ref()), facts.page)
}

#[test]
fn the_kept_comic_with_the_file_of_the_other_opens_at_the_page_of_the_other() {
    assert_eq!(opened_after_the_merge(true), (INDEX, INDEX as u32 + 1));
}

#[test]
fn the_kept_comic_with_its_own_file_opens_at_the_page_of_the_other() {
    assert_eq!(opened_after_the_merge(false), (INDEX, INDEX as u32 + 1));
}
