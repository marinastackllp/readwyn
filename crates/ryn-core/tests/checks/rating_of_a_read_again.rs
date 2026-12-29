use crate::support::Env;
use ryn_api::calls::*;
use ryn_api::{BookId, ReadOutcome, ReadingStatus};

const PIRANESI: BookId = BookId(7);

fn finished_with_three_stars_then_next_up(env: &Env) -> ryn_api::LibraryId {
    let lib = env.imported_books(&[PIRANESI]);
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
    env.core
        .set_status(&lib, PIRANESI, Some(ReadingStatus::NextUp))
        .unwrap();
    lib
}

#[test]
fn a_change_of_the_rating_of_a_book_on_next_up_keeps_the_rating_of_the_earlier_read() {
    let env = Env::new();
    let lib = finished_with_three_stars_then_next_up(&env);
    for (change, rating) in [("a new rating", Some(10)), ("\"Clear rating\"", None)] {
        env.core.set_rating(&lib, PIRANESI, rating).unwrap();
        let book = env.core.book(&lib, PIRANESI).unwrap();
        assert_eq!(book.row.rating, rating, "{change}");
        assert_eq!(
            book.reads[0].rating,
            Some(6),
            "{change} of a book that is no longer finished (status Next up) changed the rating of \
             its earlier finished read"
        );
    }
}
