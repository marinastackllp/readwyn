use super::super::zone::Fixed;
use super::tests::{book, finish, session};
use super::*;

const TODAY: Day = Day::new(2026, 10, 22);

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

#[test]
fn a_top_entry_names_the_libraries_that_hold_it_with_the_most_time_first() {
    let of = |library: &str, title: &str, author: &str| FactBook {
        library: LibraryId(library.into()),
        ..book(title, author)
    };
    let home = Facts {
        books: vec![of("home", "Emma", "Jane Austen")],
        sessions: vec![session(0, "2026-10-01T08:00:00Z", 30)],
        reads: Vec::new(),
    };
    let kids = Facts {
        books: vec![
            of("kids", "Ramona the Pest", "Beverly Cleary"),
            of("kids", "Persuasion", "Jane Austen"),
            of("kids", "Sanditon", "Jane Austen"),
        ],
        sessions: vec![
            session(0, "2026-10-02T08:00:00Z", 50),
            session(1, "2026-10-03T08:00:00Z", 20),
            session(2, "2026-10-04T08:00:00Z", 20),
        ],
        reads: vec![finish(0, "2026-10-05T08:00:00Z", None)],
    };
    let all = Facts::join(&[&home, &kids]);
    let f = figures(&Fixed(0), &all, StatsRange::Month, TODAY, TODAY);
    let libraries = |entries: &[TopEntry]| -> Vec<(String, Vec<String>)> {
        entries
            .iter()
            .map(|e| {
                let libraries = e.libraries.iter().map(|l| l.0.clone()).collect();
                (e.name.clone(), libraries)
            })
            .collect()
    };
    let named = |name: &str, libraries: &[&str]| {
        let libraries = libraries.iter().map(|l| (*l).to_owned()).collect();
        (name.to_owned(), libraries)
    };
    assert_eq!(
        libraries(&f.authors.by_time),
        [
            named("Jane Austen", &["kids", "home"]),
            named("Beverly Cleary", &["kids"]),
        ]
    );
    assert_eq!(
        libraries(&f.authors.by_books),
        [named("Beverly Cleary", &["kids"])]
    );
}
