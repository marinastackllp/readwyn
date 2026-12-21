//! The time of year in review is an estimate: the time that an average reader takes for
//! the books finished in the year (`docs/reading/stats.md`, "The time of the story").

use super::super::figures::tests::{book, finish, session};
use super::super::zone::Fixed;
use super::*;
use ryn_api::{BookId, Genre, LibraryId};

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

fn review_of(facts: &Facts) -> YearReview {
    let today = Day::new(2026, 12, 5);
    review(&Fixed(0), facts, &[], &[], 2026, today, &card_book(facts)).unwrap()
}

fn totals_seconds(r: &YearReview) -> u64 {
    match &r.cards[0] {
        ReviewCard::Totals { seconds, .. } => *seconds,
        other => panic!("the first card is the totals, not {other:?}"),
    }
}

fn summary(r: &YearReview) -> (u64, Option<String>, Option<String>) {
    match r.cards.last() {
        Some(ReviewCard::Summary {
            seconds,
            top_author,
            top_genre,
            ..
        }) => (*seconds, top_author.clone(), top_genre.clone()),
        other => panic!("the last card is the summary, not {other:?}"),
    }
}

/// 8 books of 75,000 words each, finished in 2026, and 5 minutes read in the reader.
fn eight_books() -> Facts {
    let mut facts = Facts::default();
    for i in 0..8 {
        let mut b = book(&format!("Book {i}"), "Ann Author");
        b.words = Some(75_000);
        facts.books.push(b);
        facts
            .reads
            .push(finish(i, &format!("2026-0{}-10T12:00:00Z", i + 1), None));
    }
    facts.sessions.push(session(0, "2026-01-05T20:00:00Z", 5));
    facts
}

#[test]
fn the_totals_give_the_time_of_an_average_reader_not_the_time_read() {
    let facts = eight_books();
    let r = review_of(&facts);
    // 75,000 words at 250 words per minute: 300 minutes for each book.
    assert_eq!(totals_seconds(&r), 8 * 300 * 60);
    assert_eq!(summary(&r).0, 8 * 300 * 60);
}

#[test]
fn a_book_without_words_and_pages_adds_no_time_and_a_comic_uses_its_pages() {
    let mut facts = Facts::default();
    let nothing = book("No counts", "Ann Author");
    let mut comic = book("A comic", "Cam Artist");
    comic.pages = Some(120);
    comic.comic = true;
    let mut paged = book("Pages only", "Pat Writer");
    paged.pages = Some(100);
    facts.books = vec![nothing, comic, paged];
    facts.reads = vec![
        finish(0, "2026-03-01T12:00:00Z", None),
        finish(1, "2026-04-01T12:00:00Z", None),
        finish(2, "2026-05-01T12:00:00Z", None),
    ];
    let r = review_of(&facts);
    // The comic: 120 pages at 2 pages per minute. The book with pages only: 100 pages of
    // 250 words at 250 words per minute.
    assert_eq!(totals_seconds(&r), 60 * 60 + 100 * 60);
}

#[test]
fn a_book_finished_twice_counts_twice() {
    let mut facts = Facts::default();
    let mut b = book("Twice", "Ann Author");
    b.words = Some(25_000);
    facts.books.push(b);
    facts.reads = vec![
        finish(0, "2026-02-01T12:00:00Z", None),
        finish(0, "2026-09-01T12:00:00Z", None),
    ];
    assert_eq!(totals_seconds(&review_of(&facts)), 2 * 100 * 60);
}

#[test]
fn the_top_author_and_the_top_genre_rank_by_the_estimate() {
    let mut facts = Facts::default();
    // Read long in the reader, but short: 10,000 words.
    let mut short = book("Short", "Read Long");
    short.words = Some(10_000);
    short.genre = Some(Genre::Fantasy);
    let mut long = book("Long", "Read Briefly");
    long.words = Some(200_000);
    long.genre = Some(Genre::LiteraryFiction);
    facts.books = vec![short, long];
    facts.reads = vec![
        finish(0, "2026-03-01T12:00:00Z", None),
        finish(1, "2026-04-01T12:00:00Z", None),
    ];
    for d in 1..=20 {
        facts
            .sessions
            .push(session(0, &format!("2026-02-{d:02}T20:00:00Z"), 60));
    }
    let r = review_of(&facts);
    let author = r.cards.iter().find_map(|c| match c {
        ReviewCard::TopAuthor { name, seconds, .. } => Some((name.clone(), *seconds)),
        _ => None,
    });
    assert_eq!(author, Some(("Read Briefly".into(), 800 * 60)));
    let genre = r.cards.iter().find_map(|c| match c {
        ReviewCard::TopGenre {
            name,
            seconds,
            books,
            share,
            ..
        } => Some((name.clone(), *seconds, *books, *share)),
        _ => None,
    });
    assert_eq!(
        genre,
        Some((Genre::LiteraryFiction.label().into(), 800 * 60, 1, 95))
    );
    let (_, top_author, top_genre) = summary(&r);
    assert_eq!(top_author.as_deref(), Some("Read Briefly"));
    assert_eq!(top_genre.as_deref(), Some(Genre::LiteraryFiction.label()));
}

#[test]
fn when_you_read_needs_an_hour_of_time_read_in_the_reader() {
    let has_when = |r: &YearReview| r.cards.iter().any(|c| matches!(c, ReviewCard::When { .. }));
    let mut facts = eight_books();
    assert!(!has_when(&review_of(&facts)), "5 minutes is too little");
    facts.sessions.push(session(1, "2026-02-05T20:00:00Z", 55));
    assert!(has_when(&review_of(&facts)), "60 minutes is enough");
}

#[test]
fn the_card_of_the_library_gives_the_estimate() {
    let facts = eight_books();
    let teaser = ryn_api::stats::teaser_of(&review_of(&facts), false).unwrap();
    assert_eq!(
        (teaser.year, teaser.seconds, teaser.finished),
        (2026, 8 * 300 * 60, 8)
    );
    assert_eq!(teaser.top_author.as_deref(), Some("Ann Author"));
}
