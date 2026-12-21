//! The shelf of year in review (`docs/reading/stats.md`, "The cards"): the books of each
//! month, at most 10, the books that mattered most.

use super::super::figures::tests::{at, book, finish, session};
use super::super::figures::{FactHighlight, Facts};
use super::super::zone::Fixed;
use super::*;
use ryn_api::{BookId, LibraryId};

fn book_of(facts: &Facts) -> impl Fn(usize, Option<Day>) -> ReviewBook + '_ {
    move |i, finished| ReviewBook {
        library: LibraryId("home".into()),
        book: BookId(i as u64),
        title: facts.books[i].title.clone(),
        authors: facts.books[i].authors.clone(),
        cover: None,
        finished,
    }
}

fn highlight(book: usize, when: &str) -> FactHighlight {
    FactHighlight {
        book,
        created: at(when),
        text: "A line worth keeping.".into(),
    }
}

/// 16 books: 2 in January, book 2 finished in February and again in March, and 13 in May.
/// In May, books 8 to 15 have a rating, book 4 has 2 highlights, books 5 and 6 one each,
/// book 6 has an hour of reading, and books 3 and 7 have nothing.
fn year() -> (Facts, Vec<FactHighlight>) {
    let mut facts = Facts {
        books: (0..16)
            .map(|i| book(&format!("Book {i}"), "An Author"))
            .collect(),
        ..Facts::default()
    };
    facts.reads.push(finish(0, "2026-01-05T20:00:00Z", None));
    facts.reads.push(finish(1, "2026-01-20T20:00:00Z", None));
    facts.reads.push(finish(2, "2026-02-10T20:00:00Z", None));
    facts.reads.push(finish(2, "2026-03-15T20:00:00Z", None));
    for b in 3..16 {
        let rating = (b >= 8).then_some(8);
        facts.reads.push(finish(
            b,
            &format!("2026-05-{:02}T20:00:00Z", b - 2),
            rating,
        ));
    }
    facts.sessions.push(session(6, "2026-05-02T20:00:00Z", 60));
    let highlights = vec![
        highlight(4, "2026-05-01T21:00:00Z"),
        highlight(4, "2026-05-02T21:00:00Z"),
        highlight(5, "2026-05-03T21:00:00Z"),
        highlight(6, "2026-05-04T21:00:00Z"),
    ];
    (facts, highlights)
}

fn shelf_of(facts: &Facts, highlights: &[FactHighlight]) -> Vec<ShelfMonth> {
    let today = Day::new(2026, 12, 2);
    review(
        &Fixed(0),
        facts,
        highlights,
        &[],
        2026,
        today,
        &book_of(facts),
    )
    .unwrap()
    .shelf
}

fn ids(month: &ShelfMonth) -> Vec<u64> {
    month.books.iter().map(|b| b.book.0).collect()
}

#[test]
fn each_month_with_a_finished_book_holds_its_books_in_the_order_of_their_finish() {
    let (facts, highlights) = year();
    let shelf = shelf_of(&facts, &highlights);
    let months: Vec<u8> = shelf.iter().map(|m| m.month).collect();
    assert_eq!(
        months,
        [1, 3, 5],
        "no February: book 2 shows at its latest finish"
    );
    assert_eq!(ids(&shelf[0]), [0, 1]);
    assert_eq!(shelf[0].books[1].finished, Some(Day::new(2026, 1, 20)));
    assert_eq!(ids(&shelf[1]), [2]);
    assert_eq!((shelf[0].more, shelf[1].more), (0, 0));
}

#[test]
fn a_month_of_13_books_keeps_the_10_that_mattered_most() {
    let (facts, highlights) = year();
    let may = shelf_of(&facts, &highlights).pop().unwrap();
    // The 8 rated books, then book 4 with 2 highlights, then book 6, whose one highlight
    // has an hour of reading. Books 3, 5, and 7 do not show.
    assert_eq!(ids(&may), [4, 6, 8, 9, 10, 11, 12, 13, 14, 15]);
    assert_eq!(may.more, 3);
}

#[test]
fn a_year_without_a_finished_book_has_no_shelf() {
    let mut facts = Facts {
        books: vec![book("Book 0", "An Author")],
        ..Facts::default()
    };
    facts.sessions.push(session(0, "2026-05-02T20:00:00Z", 60));
    assert!(shelf_of(&facts, &[]).is_empty());
}
