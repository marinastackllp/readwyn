//! The books that each version changed (`Store::books_changed_since`): the core keeps the
//! rows of the library list and reads again only the rows of these books
//! (`docs/storage.md`, "The kept rows of the library list").

use super::*;

fn open(dir: &Path) -> Store {
    Store::open(
        &dir.join("data"),
        &dir.join("cache/index.db"),
        Arc::new(SystemClock),
        "owner-1",
    )
    .unwrap()
}

fn added(book: u64) -> Event {
    Event::BookAdded {
        book: BookId(book),
        title: format!("Book {book}"),
        authors: vec!["Ann Author".into()],
        added_at: Timestamp(1_000 + book as i64),
    }
}

fn status(book: u64) -> Event {
    Event::StatusSet {
        book: BookId(book),
        status: Some(ryn_api::ReadingStatus::Read),
    }
}

fn books(ids: &[u64]) -> HashSet<BookId> {
    ids.iter().map(|&id| BookId(id)).collect()
}

#[test]
fn each_version_names_the_books_that_it_changed() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = open(dir.path());
    store.append(vec![added(1), added(2), added(3)]).unwrap();
    let start = store.version();
    assert_eq!(store.books_changed_since(start), Some(HashSet::new()));

    store.append(vec![status(2)]).unwrap();
    assert_eq!(store.books_changed_since(start), Some(books(&[2])));
    store
        .append(vec![status(3), Event::BookRemoved { book: BookId(1) }])
        .unwrap();
    assert_eq!(store.books_changed_since(start), Some(books(&[1, 2, 3])));
}

#[test]
fn a_change_that_can_touch_any_book_names_no_books() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = open(dir.path());
    store.append(vec![added(1), added(2)]).unwrap();
    let start = store.version();
    store
        .append(vec![Event::BooksMerged {
            kept: BookId(1),
            removed: vec![BookId(2)],
            reads: None,
        }])
        .unwrap();
    assert_eq!(store.books_changed_since(start), None);

    let start = store.version();
    store.rebuild_cache().unwrap();
    assert_eq!(store.books_changed_since(start), None);
}

#[test]
fn a_record_without_a_book_names_no_book() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = open(dir.path());
    store.append(vec![added(1), added(2)]).unwrap();
    let start = store.version();
    store
        .append(vec![
            Event::WordRemoved {
                term: "ossify".into(),
            },
            Event::SmartShelfRemoved { id: "s1".into() },
        ])
        .unwrap();
    assert_eq!(store.books_changed_since(start), Some(HashSet::new()));
    store.append(vec![status(2)]).unwrap();
    assert_eq!(store.books_changed_since(start), Some(books(&[2])));
}

/// A reading writes many changes of one book: the place, the progress, the time. Each
/// version of the reading still names its book: the core reads one row again, not the
/// whole list.
#[test]
fn the_many_changes_of_one_reading_name_its_book() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = open(dir.path());
    store.append(vec![added(1), added(2)]).unwrap();
    let start = store.version();
    let mut middle = start;
    for turn in 0..4 * KEPT_CHANGES {
        store.append(vec![status(1)]).unwrap();
        if turn == 2 * KEPT_CHANGES {
            middle = store.version();
        }
    }
    assert_eq!(store.books_changed_since(start), Some(books(&[1])));
    assert_eq!(store.books_changed_since(middle), Some(books(&[1])));
}

/// Only the changes of the same books merge: a version before another book changed
/// names that book, and a version after it does not.
#[test]
fn a_change_of_other_books_does_not_merge() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = open(dir.path());
    store.append(vec![added(1), added(2)]).unwrap();
    store.append(vec![status(1)]).unwrap();
    let inside = store.version();
    store.append(vec![status(1)]).unwrap();
    store.append(vec![status(2)]).unwrap();
    let after = store.version();
    store.append(vec![status(1)]).unwrap();
    assert_eq!(store.books_changed_since(inside), Some(books(&[1, 2])));
    assert_eq!(store.books_changed_since(after), Some(books(&[1])));
}

#[test]
fn a_version_that_the_store_no_longer_keeps_names_no_books() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = open(dir.path());
    store.append(vec![added(1), added(2)]).unwrap();
    let start = store.version();
    // Each change names another book than the change before it: no change merges.
    for turn in 0..=KEPT_CHANGES as u64 {
        store.append(vec![status(1 + turn % 2)]).unwrap();
    }
    assert_eq!(store.books_changed_since(start), None);
    // A version of another store, or one before the open, is not known.
    assert_eq!(store.books_changed_since(0), None);
}

#[test]
fn the_ids_of_a_list_come_in_the_order_of_its_rows() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = open(dir.path());
    let mut events: Vec<Event> = (1..=12).map(added).collect();
    for book in [2, 5, 9] {
        events.push(status(book));
    }
    for (book, rating) in [(3, 8), (4, 8), (7, 2)] {
        events.push(Event::RatingSet {
            book: BookId(book),
            rating: Some(rating),
            at: Timestamp(5_000),
        });
    }
    events.push(Event::BookRemoved { book: BookId(6) });
    store.append(events).unwrap();
    let scope = crate::cache::BookScope::default();
    for sort in ryn_api::SortKey::ALL {
        for descending in [false, true] {
            let query = ryn_api::BookQuery {
                sort,
                descending,
                ..ryn_api::BookQuery::default()
            };
            let rows: Vec<BookId> = store
                .cache()
                .list_books_scoped(&query, &scope, store.blobs())
                .unwrap()
                .into_iter()
                .map(|r| r.id)
                .collect();
            let ids = store.cache().list_book_ids_scoped(&query, &scope).unwrap();
            assert_eq!(ids, rows, "{sort:?}, descending {descending}");
            assert_eq!(ids.len(), 11);
        }
    }
}
