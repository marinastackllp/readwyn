//! A damaged row of the cache gives the figures of reading stats no value above the caps
//! that the cache applies to a record (`MAX_SECONDS`, `MAX_SAMPLE_AMOUNT`). The figures cut
//! a session into hours, so a session of `i64::MAX` seconds would never end.

use tempfile::TempDir;

use crate::cache::{Cache, MAX_SAMPLE_AMOUNT, MAX_SECONDS};

fn open() -> (TempDir, Cache) {
    let dir = tempfile::tempdir().unwrap();
    let (cache, _) = Cache::open(&dir.path().join("cache.db")).unwrap();
    (dir, cache)
}

/// Adds a row to `books` with SQL: a damaged cache can hold what no record gives.
fn add_book(cache: &Cache, id: i64, time_spent: i64) {
    cache
        .connection()
        .execute(
            "INSERT INTO books (id, title, sort_title, search, added_at, time_spent)
             VALUES (?1, 't', 't', '', 1, ?2)",
            [id, time_spent],
        )
        .unwrap();
}

#[test]
fn a_damaged_session_reads_with_each_value_at_its_cap() {
    let (_dir, cache) = open();
    add_book(&cache, 1, 0);
    cache
        .connection()
        .execute(
            "INSERT INTO reading_time
                 (book, started, seconds, sample_words, sample_seconds, sample_pages)
             VALUES (1, 1000, ?1, ?1, ?1, ?1)",
            [i64::MAX],
        )
        .unwrap();
    let sessions = cache.stats_sessions().unwrap();
    assert_eq!(sessions.len(), 1);
    assert_eq!(sessions[0].seconds, MAX_SECONDS);
    assert_eq!(sessions[0].sample_words, MAX_SAMPLE_AMOUNT);
    assert_eq!(sessions[0].sample_seconds, MAX_SECONDS);
    assert_eq!(sessions[0].sample_pages, MAX_SAMPLE_AMOUNT);
}

#[test]
fn a_session_below_the_caps_keeps_its_values() {
    let (_dir, cache) = open();
    add_book(&cache, 1, 0);
    cache
        .connection()
        .execute(
            "INSERT INTO reading_time
                 (book, started, seconds, sample_words, sample_seconds, sample_pages)
             VALUES (1, 1000, 600, 2500, 540, -4)",
            [],
        )
        .unwrap();
    let sessions = cache.stats_sessions().unwrap();
    assert_eq!(
        (
            sessions[0].seconds,
            sessions[0].sample_words,
            sessions[0].sample_seconds,
            sessions[0].sample_pages,
        ),
        (600, 2500, 540, 0)
    );
}

#[test]
fn a_damaged_time_read_of_a_book_reads_at_the_cap() {
    let (_dir, cache) = open();
    add_book(&cache, 1, i64::MAX);
    add_book(&cache, 2, 3600);
    let books = cache.stats_books().unwrap();
    let times: Vec<(u64, u64)> = books.iter().map(|b| (b.id.0, b.time_spent)).collect();
    assert_eq!(times, [(1, MAX_SECONDS), (2, 3600)]);
}
