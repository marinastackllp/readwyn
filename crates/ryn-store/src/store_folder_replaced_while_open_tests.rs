//! The folder of a library goes to another disk, or a restore from a backup replaces it, while
//! the library is open, before or after its first change (`docs/storage.md`, "A folder that is
//! gone"). A change then never goes into the deleted segment, and never on top of the cache of
//! the log that is gone.

use ryn_api::fault::Fault;

use super::*;
use crate::StepClock;

struct Dirs {
    root: tempfile::TempDir,
    data: PathBuf,
    cache: PathBuf,
}

fn dirs() -> Dirs {
    let root = tempfile::tempdir().unwrap();
    Dirs {
        data: root.path().join("data"),
        cache: root.path().join("cache/index.db"),
        root,
    }
}

fn open(d: &Dirs) -> Store {
    Store::open(&d.data, &d.cache, StepClock::at(1_000_000, 1000), "owner-1").unwrap()
}

fn added(book: u64) -> Event {
    Event::BookAdded {
        book: BookId(book),
        title: format!("Book {book}"),
        authors: vec!["Somebody".into()],
        added_at: Timestamp(5),
    }
}

fn rated(rating: u8) -> Event {
    Event::RatingSet {
        book: BookId(1),
        rating: Some(rating),
        at: Timestamp(9),
    }
}

fn removed(book: u64) -> Event {
    Event::BookRemoved { book: BookId(book) }
}

fn rating(store: &Store) -> Option<u8> {
    let state = store.cache().reading_state(BookId(1)).unwrap();
    state.expect("the library holds the book").rating
}

/// Copies the library folder, which holds only a log, as the file manager does before it
/// deletes the original.
fn copy(d: &Dirs) -> PathBuf {
    let copy = d.root.path().join("copy");
    fs::create_dir_all(copy.join("log")).unwrap();
    for entry in fs::read_dir(d.data.join("log")).unwrap() {
        let entry = entry.unwrap();
        fs::copy(entry.path(), copy.join("log").join(entry.file_name())).unwrap();
    }
    copy
}

/// Puts the folder `copy` in the place of the library folder.
fn replace(d: &Dirs, copy: &Path) {
    fs::remove_dir_all(&d.data).unwrap();
    fs::rename(copy, &d.data).unwrap();
}

/// The folder went to another disk. The change fails with the message of the fault, and the
/// app makes no folder under the old name. When the folder is back, a change works.
#[test]
fn a_change_after_the_folder_went_fails() {
    let d = dirs();
    let mut store = open(&d);
    store.append(vec![added(1), rated(4)]).unwrap();
    let copy = copy(&d);
    fs::remove_dir_all(&d.data).unwrap();

    let error = store
        .append(vec![rated(8)])
        .expect_err("the change is lost");
    assert_eq!(error.fault(), Some(Fault::FolderGone), "{error}");
    assert!(!d.data.exists(), "the app made the folder again");
    assert_eq!(rating(&store), Some(4));

    fs::rename(&copy, &d.data).unwrap();
    store.append(vec![rated(12)]).unwrap();
    assert_eq!(rating(&store), Some(12));
    drop(store);
    assert_eq!(rating(&open(&d)), Some(12));
}

/// A copy with the same records takes the place of the folder: the next change is in it.
#[test]
fn a_change_after_a_copy_replaced_the_folder_stays() {
    let d = dirs();
    let mut store = open(&d);
    store.append(vec![added(1), rated(4)]).unwrap();
    replace(&d, &copy(&d));

    store.append(vec![rated(8)]).unwrap();
    store.append(vec![rated(12)]).unwrap();
    drop(store);
    assert_eq!(rating(&open(&d)), Some(12));
}

/// An older backup takes the place of the folder: the library shows the books of the backup
/// and the next change, and the next open shows the same.
#[test]
fn a_change_after_an_older_backup_replaced_the_folder_stays() {
    let d = dirs();
    let mut store = open(&d);
    store.append(vec![added(1)]).unwrap();
    drop(store);
    let backup = copy(&d);
    let mut store = open(&d);
    store.append(vec![added(2), rated(4)]).unwrap();
    replace(&d, &backup);

    store.append(vec![rated(8)]).unwrap();
    assert_eq!(rating(&store), Some(8));
    assert!(!store.cache().book_exists(BookId(2)).unwrap());
    drop(store);
    let store = open(&d);
    assert_eq!(rating(&store), Some(8));
    assert!(!store.cache().book_exists(BookId(2)).unwrap());
}

/// A backup brings a removed book back. "Delete removed books" does not delete it for good:
/// the log does not say any more that the book is removed.
#[test]
fn a_compaction_after_a_backup_replaced_the_folder_keeps_the_book() {
    let d = dirs();
    let mut store = open(&d);
    store.append(vec![added(1), rated(4)]).unwrap();
    let backup = copy(&d);
    store.append(vec![removed(1)]).unwrap();
    replace(&d, &backup);

    assert_eq!(store.compact().unwrap().books_purged, 0);
    drop(store);
    assert_eq!(rating(&open(&d)), Some(4));
}

/// A library whose book 1 was removed in an earlier launch, open again without a change, and an
/// older backup in the place of its folder: the backup holds book 1.
fn open_over_a_backup(d: &Dirs) -> Store {
    let mut store = open(d);
    store.append(vec![added(1), rated(4)]).unwrap();
    let backup = copy(d);
    store.append(vec![removed(1), added(2)]).unwrap();
    drop(store);
    let store = open(d);
    replace(d, &backup);
    store
}

/// The backup comes before the first change of the launch: "Delete removed books" keeps the
/// book that it brought back.
#[test]
fn a_compaction_before_the_first_change_keeps_the_book_of_a_backup() {
    let d = dirs();
    let mut store = open_over_a_backup(&d);

    assert_eq!(store.compact().unwrap().books_purged, 0);
    assert_eq!(rating(&store), Some(4));
    drop(store);
    assert_eq!(rating(&open(&d)), Some(4));
}

/// The backup comes before the first change of the launch: the library shows the books of the
/// backup and the change, and the next open shows the same.
#[test]
fn the_first_change_after_a_backup_replaced_the_folder_stays() {
    let d = dirs();
    let mut store = open_over_a_backup(&d);

    store.append(vec![rated(8)]).unwrap();
    assert_eq!(rating(&store), Some(8));
    assert!(store.cache().book_exists(BookId(1)).unwrap());
    assert!(!store.cache().book_exists(BookId(2)).unwrap());
    drop(store);
    let store = open(&d);
    assert_eq!(rating(&store), Some(8));
    assert!(!store.cache().book_exists(BookId(2)).unwrap());
}

/// The backup comes before the first change of the launch: a new book does not take the ID of
/// a book that only the backup holds.
#[test]
fn a_new_book_id_after_a_backup_replaced_the_folder_is_free() {
    let d = dirs();
    let mut store = open(&d);
    store.append(vec![added(1)]).unwrap();
    let other = dirs();
    open(&other).append(vec![added(1), added(2)]).unwrap();
    drop(store);
    let mut store = open(&d);
    replace(&d, &other.data);

    assert_eq!(store.next_book_id().unwrap(), BookId(3));
}

/// A backup from before a compaction takes the place of the folder after the compaction. The
/// `book_removed` record of the highest book ID stayed in the log, so the cache still names
/// the book as removed. The next compaction keeps the book, and a change works.
#[test]
fn a_second_compaction_keeps_the_book_of_a_backup() {
    let d = dirs();
    let mut store = open(&d);
    store.append(vec![added(1), rated(4)]).unwrap();
    let backup = copy(&d);
    store.append(vec![removed(1)]).unwrap();
    assert_eq!(store.compact().unwrap().books_purged, 1);
    replace(&d, &backup);

    assert_eq!(store.compact().unwrap().books_purged, 0);
    assert_eq!(rating(&store), Some(4));
    store.append(vec![rated(8)]).unwrap();
    drop(store);
    assert_eq!(rating(&open(&d)), Some(8));
}

/// The log that takes the place of the folder has a segment with the number of the next
/// segment of the writer: the change goes into a segment after it.
#[test]
fn a_change_goes_after_the_segments_of_a_newer_log() {
    let d = dirs();
    open(&d).append(vec![added(1)]).unwrap();
    let older = copy(&d);
    open(&d).append(vec![rated(4)]).unwrap();
    let newer = d.root.path().join("newer");
    fs::rename(&d.data, &newer).unwrap();
    fs::rename(&older, &d.data).unwrap();
    let mut store = open(&d);
    replace(&d, &newer);

    store.append(vec![rated(8)]).unwrap();
    drop(store);
    assert_eq!(rating(&open(&d)), Some(8));
}

/// The folder goes away before the first change of the launch: a compaction and a new book ID
/// fail with the message of the fault, and the cache keeps the books.
#[test]
fn a_step_before_the_first_change_fails_without_the_folder() {
    let d = dirs();
    open(&d).append(vec![added(1), rated(4)]).unwrap();
    let mut store = open(&d);
    fs::remove_dir_all(&d.data).unwrap();

    let compaction = store.compact().expect_err("the log is gone");
    assert_eq!(compaction.fault(), Some(Fault::FolderGone), "{compaction}");
    let id = store.next_book_id().expect_err("the log is gone");
    assert_eq!(id.fault(), Some(Fault::FolderGone), "{id}");
    assert!(!d.data.exists(), "the app made the folder again");
    assert_eq!(rating(&store), Some(4));
}

/// A new library has no log folder before its first change: a book ID and a compaction work.
/// If the folder of the library goes away, they fail.
#[test]
fn a_new_library_works_until_its_folder_goes() {
    let d = dirs();
    let mut store = open(&d);
    assert_eq!(store.next_book_id().unwrap(), BookId(1));
    assert_eq!(store.compact().unwrap().books_purged, 0);

    fs::remove_dir(&d.data).unwrap();
    let id = store.next_book_id().expect_err("the folder is gone");
    assert_eq!(id.fault(), Some(Fault::FolderGone), "{id}");

    fs::create_dir(&d.data).unwrap();
    store.append(vec![added(1)]).unwrap();
    drop(store);
    assert!(open(&d).cache().book_exists(BookId(1)).unwrap());
}
