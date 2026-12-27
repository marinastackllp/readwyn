use std::path::PathBuf;

use super::super::fixtures::{entry, hash};
use super::*;

fn books(count: usize) -> Vec<BookEntry> {
    (0..count)
        .map(|n| entry(n, &format!("book-{n}"), "A book", &[], 1))
        .collect()
}

fn cover() -> BookSourceCover {
    BookSourceCover {
        path: PathBuf::from("cover.jpg"),
        width: 400,
        height: 600,
    }
}

#[test]
fn only_a_few_covers_load_at_once() {
    let books = books(20);
    let mut covers = SourceCovers::default();
    let now = Instant::now();
    let first = covers.requests(&books, now);
    assert_eq!(first.len(), AT_ONCE);
    assert_eq!(covers.requests(&books, now), []);
    covers.apply(&first[0].sha256, Some(cover()), now);
    assert_eq!(covers.shown(&books[0]), Some(&cover()));
    let next = covers.requests(&books, now);
    assert_eq!(next, [books[AT_ONCE].cover.clone()]);
}

#[test]
fn a_cover_that_failed_loads_again_later_and_not_for_ever() {
    let books = books(1);
    let file = hash(1_000);
    let mut covers = SourceCovers::default();
    let mut now = Instant::now();
    for _ in 0..TRIES {
        assert_eq!(covers.requests(&books, now).len(), 1);
        covers.apply(&file, None, now);
        assert_eq!(covers.requests(&books, now), []);
        now += COVER_AGAIN;
    }
    assert_eq!(covers.requests(&books, now), []);
    assert_eq!(covers.next_try(&books, now), None);
    covers.forget_failures();
    assert_eq!(covers.requests(&books, now).len(), 1);
}

#[test]
fn the_next_try_is_the_first_of_the_drawn_books() {
    let books = books(2);
    let mut covers = SourceCovers::default();
    let now = Instant::now();
    covers.requests(&books, now);
    covers.apply(&hash(1_000), None, now);
    covers.apply(&hash(1_001), None, now + Duration::from_secs(4));
    let later = now + Duration::from_secs(5);
    assert_eq!(
        covers.next_try(&books, later),
        Some(Duration::from_secs(10))
    );
    assert_eq!(
        covers.next_try(&books[1..], later),
        Some(Duration::from_secs(14))
    );
}
