use std::sync::Mutex;

use ryn_api::{DeveloperKeyState, ReadingStatus};

use super::*;
use crate::{DeveloperKey, PendingAuth};

struct Shelves {
    account: Mutex<String>,
    books: Mutex<Vec<RemoteBook>>,
    empty: Vec<String>,
    empty_exclusive: Vec<String>,
    reads: Mutex<Vec<String>>,
}

impl Shelves {
    fn new(books: Vec<RemoteBook>) -> Shelves {
        Shelves {
            account: Mutex::new("1".to_owned()),
            books: Mutex::new(books),
            empty: Vec::new(),
            empty_exclusive: Vec::new(),
            reads: Mutex::new(Vec::new()),
        }
    }

    fn reads(&self) -> Vec<String> {
        std::mem::take(&mut *self.reads.lock().unwrap())
    }

    fn change(&self, id: &str, at: i64, change: impl FnOnce(&mut BookState)) {
        let mut books = self.books.lock().unwrap();
        let book = books.iter_mut().find(|b| b.remote_id == id).unwrap();
        change(&mut book.state);
        book.updated_at = Some(Timestamp(at));
    }

    fn quiet(&self, id: &str, change: impl FnOnce(&mut BookState)) {
        let mut books = self.books.lock().unwrap();
        let book = books.iter_mut().find(|b| b.remote_id == id).unwrap();
        change(&mut book.state);
    }
}

impl SyncService for Shelves {
    fn id(&self) -> &'static str {
        "shelves"
    }
    fn name(&self) -> &'static str {
        "Shelves"
    }
    fn identifier_scheme(&self) -> &'static str {
        "shelves"
    }
    fn developer_key(&self) -> DeveloperKeyState {
        panic!("the read of the shelves does not call this")
    }
    fn use_saved_key(&self, _: Option<DeveloperKey>) -> bool {
        panic!("the read of the shelves does not call this")
    }
    fn changes_key(&self, _: Option<&DeveloperKey>) -> bool {
        panic!("the read of the shelves does not call this")
    }
    fn check_key(&self, _: &DeveloperKey) -> Result<(), SyncError> {
        panic!("the read of the shelves does not call this")
    }
    fn begin_auth(&self) -> Result<PendingAuth, SyncError> {
        panic!("the read of the shelves does not call this")
    }
    fn finish_auth(&self, _: &PendingAuth) -> Result<Credentials, SyncError> {
        panic!("the read of the shelves does not call this")
    }
    fn find_remote_id(&self, _: &Credentials, _: &str) -> Result<Option<String>, SyncError> {
        panic!("the read of the shelves does not call this")
    }
    fn work_ids(
        &self,
        _: &Credentials,
        _: &[String],
    ) -> Result<std::collections::HashMap<String, String>, SyncError> {
        panic!("the read of the shelves does not call this")
    }
    fn fetch_library(&self, _: &Credentials) -> Result<Vec<RemoteBook>, SyncError> {
        self.reads.lock().unwrap().push("library".to_owned());
        Ok(self.books.lock().unwrap().clone())
    }
    fn account(&self, _: &Credentials) -> Result<String, SyncError> {
        Ok(self.account.lock().unwrap().clone())
    }
    fn shelf_counts(&self, _: &Credentials) -> Result<Option<Vec<ShelfCount>>, SyncError> {
        self.reads.lock().unwrap().push("counts".to_owned());
        let books = self.books.lock().unwrap();
        let mut counts: BTreeMap<(String, bool), u64> = BTreeMap::new();
        for status in ["read", "currently-reading", "to-read"] {
            counts.insert((status.to_owned(), true), 0);
        }
        for name in &self.empty {
            counts.insert((name.clone(), false), 0);
        }
        for name in &self.empty_exclusive {
            counts.insert((name.clone(), true), 0);
        }
        for book in books.iter() {
            if let Some(status) = book.state.status {
                *counts
                    .entry((status.as_str().to_owned(), true))
                    .or_default() += 1;
            }
            if let Some(shelf) = &book.exclusive_shelf {
                *counts.entry((shelf.clone(), true)).or_default() += 1;
            }
            for shelf in &book.state.shelves {
                *counts.entry((shelf.clone(), false)).or_default() += 1;
            }
        }
        Ok(Some(
            counts
                .into_iter()
                .map(|((name, exclusive), books)| ShelfCount {
                    name,
                    books,
                    exclusive,
                })
                .collect(),
        ))
    }
    fn fetch_changed(
        &self,
        _: &Credentials,
        since: Timestamp,
    ) -> Result<Vec<RemoteBook>, SyncError> {
        self.reads.lock().unwrap().push("changed".to_owned());
        let mut books = self.books.lock().unwrap().clone();
        books.sort_by_key(|b| std::cmp::Reverse(b.updated_at));
        Ok(books
            .into_iter()
            .take_while(|b| b.updated_at.is_some_and(|t| t >= since))
            .collect())
    }
    fn fetch_shelf(&self, _: &Credentials, shelf: &str) -> Result<Vec<RemoteBook>, SyncError> {
        self.reads.lock().unwrap().push(format!("shelf {shelf}"));
        Ok(self
            .books
            .lock()
            .unwrap()
            .iter()
            .filter(|b| {
                b.state.status.is_some_and(|s| s.as_str() == shelf)
                    || b.exclusive_shelf.as_deref() == Some(shelf)
                    || b.state.shelves.iter().any(|s| s == shelf)
            })
            .cloned()
            .collect())
    }
    fn push(
        &self,
        _: &Credentials,
        _: &str,
        _: Option<&RemoteBook>,
        _: &BookState,
    ) -> Result<(), SyncError> {
        panic!("the read of the shelves does not call this")
    }
    fn switch_edition(&self, _: &Credentials, _: &RemoteBook, _: &str) -> Result<(), SyncError> {
        Err(SyncError::Status(
            500,
            "no test switches an edition here".to_owned(),
        ))
    }
    fn send_progress(&self, _: &Credentials, _: &str, _: u8) -> Result<(), SyncError> {
        panic!("the read of the shelves does not call this")
    }
}

fn credentials() -> Credentials {
    Credentials {
        token: "t".to_owned(),
        secret: "s".to_owned(),
    }
}

fn book(id: &str, status: ReadingStatus, shelves: &[&str], at: i64) -> RemoteBook {
    RemoteBook {
        remote_id: id.to_owned(),
        work_id: None,
        review_id: None,
        isbn13: None,
        title: format!("Book {id}"),
        authors: Vec::new(),
        state: BookState {
            status: Some(status),
            shelves: shelves.iter().map(|s| (*s).to_owned()).collect(),
            ..BookState::default()
        },
        exclusive_shelf: None,
        review_cut: false,
        read_count: 0,
        updated_at: Some(Timestamp(at)),
    }
}

fn abandoned(id: &str, shelves: &[&str], at: i64) -> RemoteBook {
    let mut book = book(id, ReadingStatus::Read, shelves, at);
    book.state.status = None;
    book.exclusive_shelf = Some("abandoned".to_owned());
    book
}

const DAY: i64 = 24 * 60 * 60 * 1000;
const NOW: i64 = 100 * DAY;

fn three() -> Shelves {
    Shelves::new(vec![
        book("1", ReadingStatus::Read, &["owned"], DAY),
        book("2", ReadingStatus::ToRead, &["owned", "sci-fi"], 2 * DAY),
        book("3", ReadingStatus::CurrentlyReading, &[], 3 * DAY),
    ])
}

fn first(service: &Shelves) -> RemoteCopy {
    let (copy, read) = read_library(service, &credentials(), None, Timestamp(NOW)).unwrap();
    assert_eq!(read, LibraryRead::Whole);
    service.reads();
    copy
}

fn again(service: &Shelves, copy: RemoteCopy, now: i64) -> (RemoteCopy, LibraryRead) {
    read_library(service, &credentials(), Some(copy), Timestamp(now)).unwrap()
}

fn on(copy: &RemoteCopy, id: &str) -> Option<BookState> {
    copy.books
        .iter()
        .find(|b| b.remote_id == id)
        .map(|b| b.state.clone())
}

#[test]
fn the_first_read_reads_the_whole_list_and_the_counts() {
    let service = three();
    let (copy, read) = read_library(&service, &credentials(), None, Timestamp(NOW)).unwrap();
    assert_eq!(read, LibraryRead::Whole);
    assert_eq!(service.reads(), ["counts", "library"]);
    assert_eq!(copy.books.len(), 3);
    assert_eq!(copy.shelf_counts.get("owned"), Some(&2));
    assert_eq!(copy.shelf_counts.get("to-read"), Some(&1));
    assert_eq!(copy.full_read_at, Timestamp(NOW));
}

#[test]
fn a_read_without_a_change_reads_the_counts_and_the_newest_changes_only() {
    let service = three();
    let copy = first(&service);
    let (next, read) = again(&service, copy.clone(), NOW + DAY);
    assert_eq!(read, LibraryRead::Changes { reread: vec![] });
    assert_eq!(service.reads(), ["counts", "changed"]);
    assert_eq!(next.books, copy.books);
}

#[test]
fn a_changed_book_comes_with_the_newest_changes() {
    let service = three();
    let copy = first(&service);
    service.change("1", NOW + 1, |s| {
        s.rating = Some(8);
        s.status = Some(ReadingStatus::CurrentlyReading);
    });
    let (next, read) = again(&service, copy, NOW + DAY);
    assert_eq!(read, LibraryRead::Changes { reread: vec![] });
    let one = on(&next, "1").unwrap();
    assert_eq!(one.rating, Some(8));
    assert_eq!(one.status, Some(ReadingStatus::CurrentlyReading));
    assert_eq!(next.shelf_counts.get("read"), Some(&0));
}

#[test]
fn a_book_that_leaves_or_joins_a_shelf_without_a_change_is_found_by_a_reread_of_that_shelf() {
    let service = three();
    let copy = first(&service);
    service.quiet("2", |s| s.shelves.retain(|x| x != "owned"));
    let (next, read) = again(&service, copy, NOW + DAY);
    assert_eq!(
        read,
        LibraryRead::Changes {
            reread: vec!["owned".to_owned()]
        }
    );
    assert_eq!(service.reads(), ["counts", "changed", "shelf owned"]);
    assert_eq!(on(&next, "2").unwrap().shelves, ["sci-fi"]);
    assert_eq!(on(&next, "1").unwrap().shelves, ["owned"]);

    service.quiet("1", |s| s.shelves.push("sci-fi".to_owned()));
    let (joined, read) = again(&service, next, NOW + DAY);
    assert_eq!(
        read,
        LibraryRead::Changes {
            reread: vec!["sci-fi".to_owned()]
        }
    );
    assert_eq!(on(&joined, "1").unwrap().shelves, ["owned", "sci-fi"]);
    let (_, read) = again(&service, joined, NOW + DAY);
    assert_eq!(read, LibraryRead::Changes { reread: vec![] });
}

#[test]
fn a_book_that_left_the_account_leaves_the_copy() {
    let service = three();
    service
        .books
        .lock()
        .unwrap()
        .extend((100..700).map(|i| book(&i.to_string(), ReadingStatus::Read, &[], DAY)));
    let copy = first(&service);
    service.books.lock().unwrap().retain(|b| b.remote_id != "2");
    let (next, read) = again(&service, copy, NOW + DAY);
    let LibraryRead::Changes { reread } = read else {
        panic!("{read:?}");
    };
    assert!(reread.contains(&"to-read".to_owned()), "{reread:?}");
    assert!(on(&next, "2").is_none());
    assert_eq!(next.books.len(), 602);
}

#[test]
fn a_book_that_left_the_account_from_a_custom_exclusive_shelf_leaves_the_copy() {
    for shelves in [&["sci-fi"][..], &[]] {
        let mut service = three();
        service.empty_exclusive = vec!["abandoned".to_owned()];
        service.books.lock().unwrap().extend(
            (100..700)
                .map(|i| book(&i.to_string(), ReadingStatus::Read, &[], DAY))
                .chain([abandoned("4", shelves, DAY), abandoned("5", &[], DAY)]),
        );
        let copy = first(&service);
        service.books.lock().unwrap().retain(|b| b.remote_id != "4");
        let (next, read) = again(&service, copy, NOW + DAY);
        assert!(matches!(read, LibraryRead::Changes { .. }), "{read:?}");
        assert!(on(&next, "4").is_none(), "{shelves:?}");
        assert!(on(&next, "5").is_some(), "{shelves:?}");
        assert_eq!(next.books.len(), 604);
    }
}

#[test]
fn the_books_of_a_deleted_custom_exclusive_shelf_are_read_again() {
    let service = three();
    service.books.lock().unwrap().extend(
        (100..700)
            .map(|i| book(&i.to_string(), ReadingStatus::Read, &[], DAY))
            .chain([abandoned("4", &[], DAY), abandoned("5", &["sci-fi"], DAY)]),
    );
    let copy = first(&service);
    service.books.lock().unwrap().retain_mut(|b| {
        if b.remote_id == "5" {
            b.exclusive_shelf = None;
            b.state.status = Some(ReadingStatus::Read);
        }
        b.remote_id != "4"
    });
    let (next, _) = again(&service, copy, NOW + DAY);
    assert!(on(&next, "4").is_none());
    let five = on(&next, "5").unwrap();
    assert_eq!(five.status, Some(ReadingStatus::Read));
    assert_eq!(five.shelves, ["sci-fi"]);
}

#[test]
fn the_books_of_a_shelf_that_becomes_exclusive_are_read_again() {
    let service = three();
    let copy = first(&service);
    {
        let mut books = service.books.lock().unwrap();
        let two = books.iter_mut().find(|b| b.remote_id == "2").unwrap();
        two.exclusive_shelf = Some("sci-fi".to_owned());
        two.state.status = None;
        two.state.shelves = vec!["owned".to_owned()];
    }
    let (next, _) = again(&service, copy, NOW + DAY);
    let two = on(&next, "2").unwrap();
    assert_eq!(two.status, None);
    assert_eq!(two.shelves, ["owned"]);
}

#[test]
fn a_status_that_is_pushed_takes_the_book_off_its_custom_exclusive_shelf() {
    let mut service = three();
    service.empty_exclusive = vec!["abandoned".to_owned()];
    service
        .books
        .lock()
        .unwrap()
        .push(abandoned("4", &["sci-fi"], DAY));
    let mut copy = first(&service);
    {
        let mut books = service.books.lock().unwrap();
        let four = books.iter_mut().find(|b| b.remote_id == "4").unwrap();
        four.exclusive_shelf = None;
        four.state.status = Some(ReadingStatus::Read);
    }
    copy.pushed(
        "4",
        "Book 4",
        &ServiceBookState {
            status: Some(ReadingStatus::Read),
            shelves: vec!["sci-fi".to_owned()],
            ..ServiceBookState::default()
        },
    );
    let (_, read) = again(&service, copy, NOW + DAY);
    assert_eq!(read, LibraryRead::Changes { reread: vec![] });
}

#[test]
fn a_deleted_shelf_leaves_each_book_without_a_reread() {
    let mut service = three();
    service.empty = vec!["sci-fi".to_owned()];
    let copy = first(&service);
    service.empty.clear();
    service.quiet("2", |s| s.shelves.retain(|x| x != "sci-fi"));
    let (next, read) = again(&service, copy, NOW + DAY);
    assert_eq!(read, LibraryRead::Changes { reread: vec![] });
    assert_eq!(on(&next, "2").unwrap().shelves, ["owned"]);
}

#[test]
fn another_account_or_an_old_copy_reads_the_whole_list() {
    let service = three();
    let copy = first(&service);
    let (_, read) = again(&service, copy.clone(), NOW + FULL_READ_EVERY_MILLIS);
    assert_eq!(read, LibraryRead::Whole);
    *service.account.lock().unwrap() = "2".to_owned();
    let (_, read) = again(&service, copy, NOW + DAY);
    assert_eq!(read, LibraryRead::Whole);
}

#[test]
fn rereads_that_cost_more_than_the_whole_list_are_the_whole_list() {
    let books: Vec<RemoteBook> = (0..401)
        .map(|i| book(&i.to_string(), ReadingStatus::ToRead, &["owned"], DAY))
        .collect();
    let service = Shelves::new(books);
    let copy = first(&service);
    service.books.lock().unwrap().retain(|b| b.remote_id != "7");
    let (next, read) = again(&service, copy, NOW + DAY);
    assert_eq!(read, LibraryRead::Whole);
    assert_eq!(next.books.len(), 400);
}

#[test]
fn a_push_moves_the_counts_so_the_next_read_rereads_nothing() {
    let service = three();
    let mut copy = first(&service);
    let one = ServiceBookState {
        status: Some(ReadingStatus::Read),
        shelves: Vec::new(),
        rating: Some(15),
        review: Some("Good.".to_owned()),
        review_spoilers: true,
        read_at: Some(Timestamp(DAY)),
        ..ServiceBookState::default()
    };
    service.quiet("1", |s| {
        s.shelves.clear();
        s.rating = one.rating;
        s.review = one.review.clone();
        s.review_spoilers = one.review_spoilers;
        s.read_at = one.read_at;
    });
    copy.pushed("1", "Book 1", &one);
    assert_eq!(on(&copy, "1").unwrap().shown(), one);
    service
        .books
        .lock()
        .unwrap()
        .push(book("4", ReadingStatus::ToRead, &[], NOW + 5));
    copy.pushed(
        "4",
        "Book 4",
        &ServiceBookState {
            status: Some(ReadingStatus::ToRead),
            ..ServiceBookState::default()
        },
    );
    let (next, read) = again(&service, copy, NOW + DAY);
    assert_eq!(read, LibraryRead::Changes { reread: vec![] });
    assert_eq!(on(&next, "1").unwrap().shown(), one);
    assert!(on(&next, "4").is_some());
}
