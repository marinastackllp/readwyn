//! Stats and Year in review do not count "Unknown", the stored name of a book without an
//! author, as an author.
//!
//! `docs/reading/stats.md`, "Figures": the top authors add the time and the books
//! finished "to each author of the book". `crates/ryn-api/src/details.rs`: "No author is
//! stored as "Unknown"." A book without an author has no author to add to.

#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::*;
use ryn_api::{
    BookEdit, BookId, ReadingStatus, ReviewCard, StatsQuery, StatsRange, StatsScope, Timestamp,
};
use ryn_store::StepClock;
use support::Env;

const CHILDREN: BookId = BookId(2);
const EMMA: BookId = BookId(3);
const PIRANESI: BookId = BookId(7);

#[test]
fn a_book_without_an_author_gives_no_top_author() {
    let now = Timestamp::parse_rfc3339("2026-10-22T09:00:00Z").unwrap().0;
    let env = Env::with_clock(StepClock::at(now, 1));
    let lib = env.imported();

    // Two books without an author (for example two PDFs whose files name none). Edit
    // details stores an empty author list as "Unknown".
    for book in [CHILDREN, EMMA] {
        env.core
            .edit_details(
                &lib,
                book,
                &BookEdit {
                    authors: Some(Vec::new()),
                    ..BookEdit::default()
                },
            )
            .unwrap();
    }
    let author = env.core.book(&lib, PIRANESI).unwrap().row.authors[0].clone();
    assert_ne!(author, "Unknown");

    // This year the user finishes the two books without an author and one book of a
    // real author.
    for book in [CHILDREN, EMMA, PIRANESI] {
        env.core
            .set_status(&lib, book, Some(ReadingStatus::Read))
            .unwrap();
    }

    let query = StatsQuery {
        scope: StatsScope::Library(lib.clone()),
        range: StatsRange::Year,
        day: None,
        zone: Some("UTC".into()),
        years_of: None,
    };
    let stats = env.core.reading_stats(&query).unwrap();
    assert!(stats.finished_count >= 3);
    let names: Vec<&str> = stats
        .authors
        .by_books
        .iter()
        .map(|e| e.name.as_str())
        .collect();
    assert!(
        !names.contains(&"Unknown"),
        "Stats lists \"Unknown\" (the stored name of a book without an author) as a top \
         author: {names:?}"
    );
    assert_eq!(names.first().copied(), Some(author.as_str()));

    let review = env.core.year_review(&query, 2026).unwrap();
    let top = review.cards.iter().find_map(|card| match card {
        ReviewCard::TopAuthor { name, .. } => Some(name.clone()),
        _ => None,
    });
    assert_eq!(
        top.as_deref(),
        Some(author.as_str()),
        "Year in review names \"Unknown\" as the top author of the year"
    );
}
