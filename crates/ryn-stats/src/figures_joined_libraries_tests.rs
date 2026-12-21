//! The facts of several libraries together keep each reading session on its own book
//! (`docs/reading/stats.md`).

use super::tests::{book, finish, session};
use super::*;

/// The books of the second library come after the books of the first, so a session of
/// the second library moves its book index by the number of books before it.
#[test]
fn mut_joined_sessions_keep_their_own_books() {
    let home = Facts {
        books: vec![book("Piranesi", "Susanna Clarke")],
        sessions: vec![session(0, "2026-10-01T08:00:00Z", 30)],
        reads: Vec::new(),
    };
    let work = Facts {
        books: vec![book("Dune", "Frank Herbert"), book("Emma", "Jane Austen")],
        sessions: vec![
            session(1, "2026-10-02T08:00:00Z", 20),
            session(0, "2026-10-03T08:00:00Z", 10),
        ],
        reads: Vec::new(),
    };

    let all = Facts::join(&[&home, &work]);

    let titles: Vec<&str> = all
        .sessions
        .iter()
        .map(|s| all.books[s.book].title.as_str())
        .collect();
    assert_eq!(titles, ["Piranesi", "Emma", "Dune"]);
    assert_eq!(
        all.sessions.iter().map(|s| s.book).collect::<Vec<_>>(),
        [0, 2, 1]
    );
}

/// A finished read of the second library also moves its book index by the number of
/// books before it, so its book is the book that was finished.
#[test]
fn mut_joined_reads_keep_their_own_books() {
    let home = Facts {
        books: vec![book("Piranesi", "Susanna Clarke")],
        sessions: Vec::new(),
        reads: vec![finish(0, "2026-10-01T08:00:00Z", Some(8))],
    };
    let work = Facts {
        books: vec![book("Dune", "Frank Herbert"), book("Emma", "Jane Austen")],
        sessions: Vec::new(),
        reads: vec![
            finish(1, "2026-10-02T08:00:00Z", None),
            finish(0, "2026-10-03T08:00:00Z", Some(6)),
        ],
    };

    let all = Facts::join(&[&home, &work]);

    let titles: Vec<&str> = all
        .reads
        .iter()
        .map(|r| all.books[r.book].title.as_str())
        .collect();
    assert_eq!(titles, ["Piranesi", "Emma", "Dune"]);
    assert_eq!(
        all.reads.iter().map(|r| r.book).collect::<Vec<_>>(),
        [0, 2, 1]
    );
}
