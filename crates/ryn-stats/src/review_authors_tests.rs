//! The authors of year in review (`docs/reading/stats.md`, "The cards"): each author of each
//! book read in the year, finished or not, once.

use super::super::figures::Facts;
use super::super::figures::tests::{book, finish, session};
use super::super::zone::Fixed;
use super::*;
use ryn_api::{BookId, LibraryId};

fn authors_of(facts: &Facts) -> Option<ReviewAuthors> {
    review(
        &Fixed(0),
        facts,
        &[],
        &[],
        2026,
        Day::new(2026, 12, 2),
        &|i, finished| ReviewBook {
            library: LibraryId("home".into()),
            book: BookId(i as u64),
            title: facts.books[i].title.clone(),
            authors: facts.books[i].authors.clone(),
            cover: None,
            finished,
        },
    )
    .unwrap()
    .authors
}

/// 5 books by 4 authors: book 1 is not finished, book 2 has 2 authors, book 3 has the name
/// of book 0 in other case and with spaces, and book 4 was read only in 2025.
#[test]
fn the_authors_are_counted_once_and_named_by_time() {
    let mut two = book("Book 2", "Ann Leckie");
    two.authors.push("Ted Chiang".into());
    let mut facts = Facts {
        books: vec![
            book("Book 0", "Susanna Clarke"),
            book("Book 1", "Kazuo Ishiguro"),
            two,
            book("Book 3", " susanna clarke "),
            book("Book 4", "Old Author"),
        ],
        ..Facts::default()
    };
    facts.reads.push(finish(0, "2026-02-01T20:00:00Z", None));
    facts.reads.push(finish(2, "2026-03-01T20:00:00Z", None));
    facts.reads.push(finish(3, "2026-04-01T20:00:00Z", None));
    facts.reads.push(finish(4, "2025-04-01T20:00:00Z", None));
    facts.sessions.push(session(1, "2026-05-01T20:00:00Z", 90));
    facts.sessions.push(session(0, "2026-01-20T20:00:00Z", 30));
    facts.sessions.push(session(3, "2026-03-20T20:00:00Z", 30));
    facts.sessions.push(session(2, "2026-02-20T20:00:00Z", 20));
    facts.sessions.push(session(4, "2025-03-20T20:00:00Z", 600));
    let authors = authors_of(&facts).expect("the year has authors");
    assert_eq!(authors.count, 4);
    // Susanna Clarke has 60 minutes over 2 books, Ann Leckie and Ted Chiang 20 each.
    assert_eq!(
        authors.names,
        ["Kazuo Ishiguro", "Susanna Clarke", "Ann Leckie"]
    );
}

#[test]
fn a_year_of_one_author_has_one_name() {
    let mut facts = Facts {
        books: vec![book("Book 0", "Kazuo Ishiguro")],
        ..Facts::default()
    };
    facts.reads.push(finish(0, "2026-02-01T20:00:00Z", None));
    assert_eq!(
        authors_of(&facts),
        Some(ReviewAuthors {
            count: 1,
            names: vec!["Kazuo Ishiguro".into()],
        })
    );
}
