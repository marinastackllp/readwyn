use super::super::zone::Fixed;
use super::tests::{at, book, session};
use super::*;

fn library(size: usize) -> Facts {
    let mut facts = Facts::default();
    let first = at("2016-10-22T20:00:00Z").0;
    let step = 10 * 365 * 86_400_000 / size as i64;
    for i in 0..size {
        let mut b = book(&format!("Book {i}"), &format!("Author {}", i / 2));
        b.pages = Some(200);
        b.genre = Some(Genre::LiteraryFiction);
        facts.books.push(b);
        let at = Timestamp(first + i as i64 * step);
        facts.reads.push(FactRead {
            book: i,
            started: None,
            finished: at,
            rating: Some(8),
        });
        facts.sessions.push(FactSession {
            started: at,
            sample_words: 2000,
            sample_seconds: 480,
            ..session(i, "2026-10-22T20:00:00Z", 10)
        });
    }
    facts
}

fn assert_time_in_line_with_the_size(range: StatsRange, size: usize) {
    let today = Day::new(2026, 10, 22);
    let libraries = [size, 4 * size].map(library);
    ryn_test_rules::cpu::assert_linear(
        &format!("the time of the figures of {range:?}"),
        size,
        |n| &libraries[usize::from(n > size)],
        |facts| figures(&Fixed(3600), facts, range, today, today),
    );
}

#[test]
fn the_figures_of_a_year_of_a_large_library_take_a_time_in_line_with_its_size() {
    assert_time_in_line_with_the_size(StatsRange::Year, 400);
}

#[test]
fn the_figures_of_all_time_of_a_large_library_take_a_time_in_line_with_its_size() {
    assert_time_in_line_with_the_size(StatsRange::AllTime, 400);
}
