//! The card "Your highest rated" of year in review counts the other books with the rating,
//! not the other reads: a book finished twice is not "1 more book with 5 stars".

use super::super::figures::tests::{book, finish};
use super::super::zone::Fixed;
use super::*;
use ryn_api::{BookId, LibraryId};

fn card_book(facts: &Facts) -> impl Fn(usize, Option<Day>) -> ReviewBook + '_ {
    move |i, finished| ReviewBook {
        library: LibraryId("home".into()),
        book: BookId(i as u64),
        title: facts.books[i].title.clone(),
        authors: facts.books[i].authors.clone(),
        cover: None,
        finished,
    }
}

fn highest_rated(facts: &Facts) -> (u8, u32, usize) {
    let today = Day::new(2026, 12, 2);
    let r = review(&Fixed(0), facts, &[], &[], 2026, today, &card_book(facts)).unwrap();
    r.cards
        .iter()
        .find_map(|c| match c {
            ReviewCard::HighestRated {
                rating,
                others,
                covers,
                ..
            } => Some((*rating, *others, covers.len())),
            _ => None,
        })
        .expect("the year has a rated finished read")
}

#[test]
fn a_book_read_twice_is_not_one_more_book_with_the_rating() {
    // Piranesi, finished twice in 2026, both reads with 5 stars. No other book.
    let mut facts = Facts {
        books: vec![book("Piranesi", "Susanna Clarke")],
        ..Facts::default()
    };
    facts
        .reads
        .push(finish(0, "2026-03-10T20:00:00Z", Some(10)));
    facts
        .reads
        .push(finish(0, "2026-09-20T20:00:00Z", Some(10)));
    let (rating, others, covers) = highest_rated(&facts);
    assert_eq!(rating, 10);
    assert_eq!(covers, 0, "no other book has 5 stars");
    assert_eq!(
        others, 0,
        "bug: the card says \"and {others} more book with 5 stars\", but Piranesi is the only \
         book with 5 stars"
    );

    // With one other book of 5 stars, the card says 1 more book, not 2.
    facts
        .books
        .push(book("Klara and the Sun", "Kazuo Ishiguro"));
    facts
        .reads
        .push(finish(1, "2026-05-01T20:00:00Z", Some(10)));
    facts.reads.sort_by_key(|r| r.finished);
    let (_, others, covers) = highest_rated(&facts);
    assert_eq!(covers, 1);
    assert_eq!(
        others, 1,
        "bug: the card says \"and {others} more books with 5 stars\", but only one other book \
         has 5 stars"
    );
}

/// The card shows every other book with the highest rating, up to the grid of the card
/// (`docs/reading/stats.md`, "The grid of a card"), and no book of a lower rating.
#[test]
fn the_card_shows_the_books_of_the_highest_rating_only_up_to_its_grid() {
    let mut facts = Facts::default();
    for i in 0..20 {
        facts.books.push(book(&format!("Book {i}"), "An Author"));
        // 15 books with 5 stars, 5 books with 4 stars.
        let rating = if i < 15 { 10 } else { 8 };
        facts.reads.push(finish(
            i,
            &format!("2026-03-{:02}T20:00:00Z", i + 1),
            Some(rating),
        ));
    }
    let today = Day::new(2026, 12, 2);
    let r = review(&Fixed(0), &facts, &[], &[], 2026, today, &card_book(&facts)).unwrap();
    let Some(ReviewCard::HighestRated {
        rating,
        others,
        covers,
        book,
    }) = r
        .cards
        .iter()
        .find(|c| matches!(c, ReviewCard::HighestRated { .. }))
    else {
        panic!("the year has a rated finished read")
    };
    assert_eq!((*rating, *others), (10, 14));
    assert_eq!(covers.len(), ryn_api::stats::CARD_GRID_COVERS - 1);
    let shown: Vec<u64> = std::iter::once(book)
        .chain(covers)
        .map(|b| b.book.0)
        .collect();
    assert!(shown.iter().all(|&i| i < 15), "only 5 stars: {shown:?}");
    let mut distinct = shown.clone();
    distinct.sort_unstable();
    distinct.dedup();
    assert_eq!(distinct.len(), shown.len(), "each book once");
}
