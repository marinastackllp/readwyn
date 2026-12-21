//! A sum of the figures stays in its type: a damaged cache or a hostile log can give a
//! value near the end of the range, and a few of them must not overflow.

use super::super::zone::Fixed;
use super::tests::{book, finish, session};
use super::*;

const TODAY: Day = Day::new(2026, 10, 22);
/// The largest value that the cache can hold.
const HUGE: u64 = i64::MAX as u64;

#[test]
fn the_samples_of_three_sessions_with_the_most_words_do_not_overflow() {
    let mut facts = Facts {
        books: vec![book("Piranesi", "Susanna Clarke")],
        ..Facts::default()
    };
    for _ in 0..3 {
        let mut s = session(0, "2026-10-20T10:00:00Z", 1);
        s.sample_words = HUGE;
        s.sample_seconds = 60;
        facts.sessions.push(s);
    }
    let f = figures(&Fixed(0), &facts, StatsRange::Week, TODAY, TODAY);
    assert_eq!(f.seconds, 180);
    assert!(f.words_per_minute.is_some());
}

#[test]
fn the_samples_of_three_sessions_with_the_most_seconds_do_not_overflow() {
    let mut facts = Facts {
        books: vec![book("Piranesi", "Susanna Clarke")],
        ..Facts::default()
    };
    for _ in 0..3 {
        let mut s = session(0, "2026-10-20T10:00:00Z", 1);
        s.sample_words = 100;
        s.sample_seconds = HUGE;
        facts.sessions.push(s);
    }
    let f = figures(&Fixed(0), &facts, StatsRange::Week, TODAY, TODAY);
    assert_eq!(f.seconds, 180);
    assert_eq!(f.words_per_minute, Some(0));
}

#[test]
fn the_words_of_three_finished_books_with_the_most_words_stop_at_the_largest_count() {
    let mut facts = Facts::default();
    for (i, title) in ["One", "Two", "Three"].into_iter().enumerate() {
        let mut b = book(title, "Ann Writer");
        b.words = Some(HUGE);
        facts.books.push(b);
        facts.reads.push(finish(i, "2026-10-20T10:00:00Z", None));
    }
    let f = figures(&Fixed(0), &facts, StatsRange::Week, TODAY, TODAY);
    assert_eq!(f.counted_books, 3);
    assert_eq!(f.words, u64::MAX);
}

#[test]
fn three_books_of_one_author_with_the_most_time_read_stop_at_the_largest_time() {
    let mut facts = Facts::default();
    for title in ["One", "Two", "Three"] {
        let mut b = book(title, "Ann Writer");
        b.time_spent = HUGE;
        facts.books.push(b);
    }
    let f = figures(&Fixed(0), &facts, StatsRange::AllTime, TODAY, TODAY);
    assert_eq!(f.undated_seconds, u64::MAX);
    assert_eq!(f.total_seconds, u64::MAX);
    assert_eq!(f.authors.by_time[0].name, "Ann Writer");
    assert_eq!(f.authors.by_time[0].seconds, u64::MAX);
}

#[test]
fn the_time_without_a_date_and_the_time_of_a_session_stop_at_the_largest_time() {
    let mut a = book("One", "Ann Writer");
    a.time_spent = HUGE;
    let mut b = book("Two", "Bea Writer");
    b.time_spent = HUGE;
    let mut facts = Facts {
        books: vec![a, b, book("Three", "Cy Writer")],
        ..Facts::default()
    };
    let mut s = session(2, "2026-10-20T10:00:00Z", 0);
    s.seconds = 2;
    facts.sessions.push(s);
    let f = figures(&Fixed(0), &facts, StatsRange::AllTime, TODAY, TODAY);
    assert_eq!(f.seconds, 2);
    assert_eq!(f.undated_seconds, 2 * HUGE);
    assert_eq!(f.total_seconds, u64::MAX);
}
