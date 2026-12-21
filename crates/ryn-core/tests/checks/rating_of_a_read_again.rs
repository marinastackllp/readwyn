//! A new rating (or "Clear rating") of a book that is no longer finished keeps the rating
//! of its earlier finished read.
//!
//! `docs/features.md` row 2: "A finished read has a rating: the rating of the book when
//! the read finished. While the book stays finished, a new rating of the book is also the
//! rating of its last read."

#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::*;
use ryn_api::{BookId, ReadOutcome, ReadingStatus};
use support::Env;

const PIRANESI: BookId = BookId(7);

/// Reads Piranesi once with 3 stars, then puts it on "Next up" to read it again.
fn finished_with_three_stars_then_next_up(env: &Env) -> ryn_api::LibraryId {
    let lib = env.imported();
    env.core
        .set_status(&lib, PIRANESI, Some(ReadingStatus::CurrentlyReading))
        .unwrap();
    env.core
        .set_status(&lib, PIRANESI, Some(ReadingStatus::Read))
        .unwrap();
    env.core.set_rating(&lib, PIRANESI, Some(6)).unwrap();
    let reads = env.core.book(&lib, PIRANESI).unwrap().reads;
    assert_eq!(reads.len(), 1);
    assert_eq!(
        (reads[0].outcome, reads[0].rating),
        (ReadOutcome::Finished, Some(6)),
        "set-up: the finished read has the rating of the finished book"
    );
    // The reader wants to read the book again: it is no longer finished.
    env.core
        .set_status(&lib, PIRANESI, Some(ReadingStatus::NextUp))
        .unwrap();
    lib
}

#[test]
fn a_new_rating_of_a_book_on_next_up_keeps_the_rating_of_the_earlier_read() {
    let env = Env::new();
    let lib = finished_with_three_stars_then_next_up(&env);
    env.core.set_rating(&lib, PIRANESI, Some(10)).unwrap();
    let book = env.core.book(&lib, PIRANESI).unwrap();
    assert_eq!(book.row.rating, Some(10), "the book has the new rating");
    assert_eq!(
        book.reads[0].rating,
        Some(6),
        "bug: a new rating of a book that is no longer finished (status Next up) \
         overwrote the rating of its earlier finished read"
    );
}

#[test]
fn clear_rating_of_a_book_on_next_up_keeps_the_rating_of_the_earlier_read() {
    let env = Env::new();
    let lib = finished_with_three_stars_then_next_up(&env);
    env.core.set_rating(&lib, PIRANESI, None).unwrap();
    let book = env.core.book(&lib, PIRANESI).unwrap();
    assert_eq!(book.row.rating, None, "the book has no rating now");
    assert_eq!(
        book.reads[0].rating,
        Some(6),
        "bug: \"Clear rating\" of a book that is no longer finished (status Next up) \
         erased the rating of its earlier finished read"
    );
}
