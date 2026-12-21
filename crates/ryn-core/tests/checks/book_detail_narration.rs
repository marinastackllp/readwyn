//! The detail of a book says whether its reading file has a recorded narration: "Listen"
//! of the menu of the book says "Narration · From the book" (`BookMenu.dc.html`,
//! `BookDetail::narrated`).

#[path = "../support/mod.rs"]
mod support;

use ryn_api::BookId;
use ryn_api::calls::*;
use support::Env;

const PIRANESI: BookId = BookId(7);

#[test]
fn the_detail_of_a_book_with_read_along_audio_says_that_it_is_narrated() {
    use ryn_fixtures::narration::{self, Voice};

    let env = Env::new();
    let lib = env.imported();
    let file = env.file(
        "night-crossing.epub",
        &narration::epub(&Voice::Tone).unwrap(),
    );
    let book = env.core.add_books(&lib, &[file]).unwrap().added[0];
    assert!(env.core.book(&lib, book).unwrap().narrated);
    // The second look gives the same answer.
    assert!(env.core.book(&lib, book).unwrap().narrated);
}

#[test]
fn the_detail_of_a_book_without_read_along_audio_says_that_it_is_not_narrated() {
    let env = Env::new();
    let lib = env.imported();
    assert!(!env.core.book(&lib, PIRANESI).unwrap().narrated);
}
