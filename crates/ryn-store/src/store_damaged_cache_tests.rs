use ryn_api::BookQuery;

use super::*;
use crate::{StepClock, damage_table};

struct Dirs {
    _root: tempfile::TempDir,
    data: PathBuf,
    cache: PathBuf,
}

fn library() -> Dirs {
    let root = tempfile::tempdir().unwrap();
    let d = Dirs {
        data: root.path().join("data"),
        cache: root.path().join("cache/index.db"),
        _root: root,
    };
    open(&d).unwrap().append(vec![added(1, "Dune")]).unwrap();
    d
}

fn library_with_a_damaged_cache(table: &str) -> Dirs {
    let d = library();
    damage_table(&d.cache, table);
    d
}

fn open(d: &Dirs) -> Result<Store, StoreError> {
    Store::open(&d.data, &d.cache, StepClock::at(1_000_000, 1000), "owner-1")
}

fn added(book: u64, title: &str) -> Event {
    Event::BookAdded {
        book: BookId(book),
        title: title.into(),
        authors: vec!["Somebody".into()],
        added_at: Timestamp(book as i64),
    }
}

fn titles(store: &Store) -> Result<Vec<String>, StoreError> {
    let books = store
        .cache()
        .list_books(&BookQuery::default(), store.blobs())?;
    Ok(books.into_iter().map(|b| b.title).collect())
}

#[test]
fn an_open_makes_a_cache_with_a_damaged_page_of_its_marks_again() {
    for table in ["applied", "segments"] {
        let d = library_with_a_damaged_cache(table);
        let mut store = open(&d).unwrap();
        assert_eq!(titles(&store).unwrap(), ["Dune"], "{table}");
        store.append(vec![added(2, "Emma")]).unwrap();
        drop(store);
        assert_eq!(titles(&open(&d).unwrap()).unwrap().len(), 2, "{table}");
    }
}

#[test]
fn an_open_after_a_list_that_found_a_damaged_page_lists_the_books() {
    let d = library_with_a_damaged_cache("books");
    let _ = titles(&open(&d).unwrap());
    assert_eq!(titles(&open(&d).unwrap()).unwrap(), ["Dune"]);
}

#[test]
fn a_log_that_does_not_read_keeps_the_files_of_a_damaged_cache() {
    let d = library();
    let mut store = open(&d).unwrap();
    let unread = d.data.join("log").join("000009.jsonl");
    fs::write(&unread, "damaged\ndamaged\n").unwrap();
    store.cache_state = CacheState::Damaged;
    assert!(store.rebuild_cache().is_err());
    store.mend_cache().unwrap();
    assert_eq!(titles(&store).unwrap(), ["Dune"]);

    fs::remove_file(&unread).unwrap();
    store.append(vec![added(2, "Emma")]).unwrap();
    assert_eq!(store.cache_state, CacheState::Whole);
    assert_eq!(titles(&store).unwrap().len(), 2);
}

#[cfg(unix)]
#[test]
fn a_cache_that_cannot_be_made_again_shows_no_library_without_books() {
    let d = library();
    let mut store = open(&d).unwrap();
    let folder = d.cache.parent().unwrap();
    fs::remove_dir_all(folder).unwrap();
    fs::write(folder, "a file in the place of the folder").unwrap();
    store.cache_state = CacheState::Damaged;
    assert!(store.rebuild_cache().is_err());
    assert!(store.mend_cache().is_err());
    assert!(titles(&store).is_err());

    fs::remove_file(folder).unwrap();
    store.mend_cache().unwrap();
    assert_eq!(titles(&store).unwrap(), ["Dune"]);
}
