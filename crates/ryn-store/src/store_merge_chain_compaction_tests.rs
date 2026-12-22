//! A compaction after a chain of merges (`docs/storage.md`, "Deletion"): the log keeps the way
//! from each removed book to the book that has its data.

use super::*;
use crate::StepClock;

fn open(dir: &Path) -> Store {
    Store::open(
        &dir.join("data"),
        &dir.join("cache/index.db"),
        StepClock::at(1_000_000, 1000),
        "owner-1",
    )
    .unwrap()
}

/// A store with the books 1 to `last`.
fn with_books(dir: &Path, last: u64) -> Store {
    let mut store = open(dir);
    let books = (1..=last)
        .map(|book| Event::BookAdded {
            book: BookId(book),
            title: format!("Book {book}"),
            authors: vec!["Somebody".into()],
            added_at: Timestamp(book as i64),
        })
        .collect();
    store.append(books).unwrap();
    store
}

fn merge(store: &mut Store, removed: u64, kept: u64) {
    store
        .append(vec![
            Event::BooksMerged {
                kept: BookId(kept),
                removed: vec![BookId(removed)],
                reads: None,
            },
            Event::BookRemoved {
                book: BookId(removed),
            },
        ])
        .unwrap();
}

/// The books that the merges give for `book`, one after the other.
fn way(store: &Store, book: u64) -> Vec<u64> {
    let mut way = Vec::new();
    let mut current = BookId(book);
    while let Some(kept) = store.cache().merged_into(current).unwrap() {
        way.push(kept.0);
        current = kept;
    }
    way
}

/// The count of the merges in the log.
fn merges_in_the_log(store: &Store) -> usize {
    store
        .segments()
        .unwrap()
        .iter()
        .flat_map(|path| log::read_segment(path).unwrap().records)
        .filter(|record| matches!(record.event, Event::BooksMerged { .. }))
        .count()
}

#[test]
fn a_compaction_keeps_each_merge_of_a_chain() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = with_books(dir.path(), 4);
    merge(&mut store, 1, 2);
    merge(&mut store, 2, 3);
    assert_eq!(way(&store, 1), [2, 3]);

    assert_eq!(store.compact().unwrap().books_purged, 2);
    assert_eq!(way(&store, 1), [2, 3], "after the compaction");
    assert_eq!(way(&store, 2), [3], "after the compaction");

    // The books 1 and 2 left the cache with the first compaction. The chain grows, and a
    // second compaction keeps it too.
    merge(&mut store, 3, 4);
    assert_eq!(store.compact().unwrap().books_purged, 1);
    assert_eq!(way(&store, 1), [2, 3, 4], "after the second compaction");
    drop(store);
    assert_eq!(way(&open(dir.path()), 1), [2, 3, 4], "after an open");
}

/// The user removed the book at the end of the chain: no book has the data of the books of
/// the chain, so their merges go with it.
#[test]
fn a_compaction_deletes_the_merges_that_lead_to_a_removed_book() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = with_books(dir.path(), 4);
    merge(&mut store, 1, 2);
    merge(&mut store, 2, 3);
    store.compact().unwrap();
    store
        .append(vec![Event::BookRemoved { book: BookId(3) }])
        .unwrap();
    store.compact().unwrap();
    assert_eq!(merges_in_the_log(&store), 0);
}
