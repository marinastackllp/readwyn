//! Regression tests of the facets of a book with very many values: a sync from a Kobo can
//! put one book on 200,000 shelves. The test measures the time for two counts of shelves, one 4
//! times the other. A count whose work grows with the values takes about 4 times as long;
//! a count whose work grows with the square of the values takes about 16 times as long.

use std::time::Duration;

use ryn_test_rules::cpu::per_run;

use ryn_api::{BookId, Timestamp};

use super::*;

fn row(id: u64, shelves: Vec<String>) -> BookRow {
    BookRow {
        id: BookId(id),
        title: format!("Book {id}"),
        authors: vec!["Anthony Trollope".into(), "Anthony Trollope".into()],
        series: None,
        status: None,
        shelves,
        rating: None,
        percent_read: None,
        last_read: None,
        date_added: Timestamp(id as i64),
        languages: Vec::new(),
        formats: Vec::new(),
        readable: true,
        cover_path: None,
        thumb_path: None,
        highlights: 0,
        notes: 0,
        series_group: None,
    }
}

fn shelves(count: usize) -> Vec<String> {
    (0..count).map(|i| format!("Collection {i}")).collect()
}

/// The CPU time of one count of `rows`: the mean of counts that take 250 ms of CPU time or
/// more (`ryn_test_rules::cpu::per_run`). The load of other processes does not move it,
/// and one count takes a few milliseconds, less than a tick of Windows (15.6 ms).
fn best_time(rows: &[BookRow]) -> Duration {
    per_run(|| {
        std::hint::black_box(of_rows(std::hint::black_box(rows)));
    })
}

/// Each value counts each book once, also when a book repeats it, and also for a book
/// with many values.
#[test]
fn sec_facets_count_each_value_of_a_book_once() {
    let mut many = shelves(3_000);
    many.extend(shelves(3_000));
    let rows = [
        row(1, many),
        row(2, vec!["Collection 7".into(), "Collection 7".into()]),
    ];
    let facets = of_rows(&rows);
    assert_eq!(facets.total, 2);
    assert_eq!(facets.shelves.len(), 3_000);
    let count = |value: &str| {
        facets
            .shelves
            .iter()
            .find(|v| v.value == value)
            .map(|v| v.count)
    };
    assert_eq!(count("Collection 0"), Some(1));
    assert_eq!(count("Collection 7"), Some(2));
    assert_eq!(count("Collection 2999"), Some(1));
    assert_eq!(
        facets.authors,
        [FacetValue {
            value: "Anthony Trollope".into(),
            count: 2,
        }]
    );
}

/// The shelves of one book must not make the count of the facets take time that grows
/// with the square of the shelves: 4 times the shelves must take less than 8 times as
/// long (`docs/security.md`, "A lookup in a list of the data uses a map or an index").
#[test]
fn sec_facets_of_a_book_on_many_shelves_scale_linearly() {
    // Warm up the allocator and the code.
    let _ = best_time(&[row(1, shelves(2_000))]);
    let small = best_time(&[row(1, shelves(10_000))]);
    let large = best_time(&[row(1, shelves(40_000))]);
    let ratio = large.as_secs_f64() / small.as_secs_f64().max(1e-6);
    assert!(
        ratio < 8.0,
        "4 times the shelves took {ratio:.1} times as long ({small:?}, {large:?})"
    );
}
