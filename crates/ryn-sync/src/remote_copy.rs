//! The copy of the shelves of an account that the app keeps between two syncs, and the read
//! that brings it up to date with few requests. With few changes, a read of a library of
//! any size takes about three requests: the list of the shelves, one page of changes, and
//! the user ID once for each run of the app.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use ryn_api::{ServiceBookState, Timestamp};
use serde::{Deserialize, Serialize};

use crate::{BookState, Credentials, RemoteBook, SyncError, SyncService};

/// A read of the whole list of the shelves at least this often: 90 days. A change that the
/// read of the changes cannot see (a fault of the counts of the shelves) lasts at most so
/// long.
pub const FULL_READ_EVERY_MILLIS: i64 = 90 * 24 * 60 * 60 * 1000;

/// How far before the last change of the copy the read of the changes starts: 10 minutes.
/// Two changes of one second, and a change that the service writes a moment late, are read
/// again, not lost.
pub const CHANGES_OVERLAP_MILLIS: i64 = 10 * 60 * 1000;

/// The books per page of the review list. A reread of the shelves that would take more pages
/// than a read of the whole list is a read of the whole list.
pub const BOOKS_PER_PAGE: u64 = 200;

/// One shelf of the account as the list of the shelves gives it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShelfCount {
    pub name: String,
    /// The number of books on the shelf.
    pub books: u64,
    /// The shelf is exclusive: a book is on one exclusive shelf at most.
    pub exclusive: bool,
}

/// The copy of the shelves of one account.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RemoteCopy {
    /// The account of the copy ([`SyncService::account`]). The copy of another account is no
    /// copy.
    pub account: String,
    /// Each book on a shelf of the account.
    pub books: Vec<RemoteBook>,
    /// The number of books on each shelf that the copy counts: each exclusive shelf of a
    /// status, and each shelf that is not exclusive and has no name of a status. Empty if the
    /// service gives no list of its shelves.
    pub shelf_counts: BTreeMap<String, u64>,
    /// The time of the last read of the whole list.
    pub full_read_at: Timestamp,
    /// The time of the last read.
    pub read_at: Timestamp,
}

/// What a read of the shelves read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LibraryRead {
    /// The whole list: the first read, the read of another account, a copy older than
    /// [`FULL_READ_EVERY_MILLIS`], a service without the counts of its shelves, or counts
    /// that a reread of their shelves would cost more than the whole list.
    Whole,
    /// The changes since the last read, and a reread of each named shelf whose count did
    /// not add up.
    Changes { reread: Vec<String> },
}

/// The names of the shelves of `book` that the copy counts: the shelf of its status, and
/// its shelves that are not exclusive.
fn counted_shelves(book: &BookState) -> BTreeSet<String> {
    book.status
        .map(|s| s.as_str().to_owned())
        .into_iter()
        .chain(book.shelves.iter().cloned())
        .collect()
}

/// The shelves of `counts` that the copy counts: each shelf that is not exclusive, and each
/// exclusive shelf that is a status. An exclusive shelf of the user that is no status is no
/// shelf of the library, and a shelf named like a status that is not exclusive is none either
/// (`GoodreadsService::fetch_library`).
fn counted(counts: &[ShelfCount]) -> BTreeMap<String, u64> {
    counts
        .iter()
        .filter(|c| c.exclusive == c.name.parse::<ryn_api::ReadingStatus>().is_ok())
        .map(|c| (c.name.clone(), c.books))
        .collect()
}

/// The counts of the shelves, or `None` if the service gives none or its list does not
/// read: then the read reads the whole list, as before the counts. An error that stops the
/// sync ([`SyncError::stops_the_sync`]) stays an error.
fn counts_of(
    service: &dyn SyncService,
    credentials: &Credentials,
) -> Result<Option<Vec<ShelfCount>>, SyncError> {
    match service.shelf_counts(credentials) {
        Ok(counts) => Ok(counts),
        Err(e) if e.stops_the_sync() => Err(e),
        Err(_) => Ok(None),
    }
}

/// The pages of a read of `books` books.
fn pages(books: u64) -> u64 {
    books.div_ceil(BOOKS_PER_PAGE).max(1)
}

impl RemoteCopy {
    /// Whether a book of the account can have `status`: only an exclusive shelf takes a book
    /// off the exclusive shelf that it is on. True if the service gives no list of its shelves.
    pub fn takes_status(&self, status: ryn_api::ReadingStatus) -> bool {
        self.shelf_counts.is_empty() || self.shelf_counts.contains_key(status.as_str())
    }

    /// Adds `delta` to the count of each shelf that `book` left or joined between `before`
    /// and `after`.
    fn count_move(&mut self, before: Option<&BookState>, after: Option<&BookState>) {
        let before = before.map(counted_shelves).unwrap_or_default();
        let after = after.map(counted_shelves).unwrap_or_default();
        for left in before.difference(&after) {
            let count = self.shelf_counts.entry(left.clone()).or_default();
            *count = count.saturating_sub(1);
        }
        for joined in after.difference(&before) {
            *self.shelf_counts.entry(joined.clone()).or_default() += 1;
        }
    }

    /// Puts `book` into the copy in place of the book with its id, and counts its moves.
    fn put(&mut self, book: RemoteBook) {
        match self
            .books
            .iter()
            .position(|b| b.remote_id == book.remote_id)
        {
            Some(i) => {
                let before = std::mem::replace(&mut self.books[i], book);
                let after = self.books[i].state.clone();
                self.count_move(Some(&before.state), Some(&after));
            }
            None => {
                self.count_move(None, Some(&book.state));
                self.books.push(book);
            }
        }
    }

    /// The copy after a push to the book `remote_id`: the book has the state `pushed`. A
    /// book that the copy does not have joins it with `title`. The counts of its shelves
    /// follow, so that the next read sees only the changes of others. The time of its last
    /// change does not move: the next read of the changes reads the book again.
    pub fn pushed(&mut self, remote_id: &str, title: &str, pushed: &ServiceBookState) {
        let book = match self.books.iter().find(|b| b.remote_id == remote_id) {
            Some(book) => book.clone(),
            None => RemoteBook {
                remote_id: remote_id.to_owned(),
                work_id: None,
                review_id: None,
                isbn13: None,
                title: title.to_owned(),
                authors: Vec::new(),
                state: BookState::default(),
                review_cut: false,
                updated_at: None,
            },
        };
        let mut state = book.state.clone();
        // The status of the service stays if the library has none: the push never takes a
        // book off its exclusive shelf.
        state.status = pushed.status.or(state.status);
        state.shelves = pushed.shelves.clone();
        state.rating = pushed.rating;
        state.review = pushed.review.clone();
        state.review_spoilers = pushed.review_spoilers;
        state.read_at = pushed.read_at;
        self.put(RemoteBook { state, ..book });
    }
}

/// Reads the shelves of the account of `credentials` and returns the copy of them.
/// With `saved`, the copy of the last read, it reads only what changed since:
///
/// 1. The list of the shelves with the number of books on each.
/// 2. The review list sorted by the time of the last change, newest first, down to the
///    last change of `saved` less [`CHANGES_OVERLAP_MILLIS`]. Each change of a book moves
///    that time, except a book that leaves a shelf that is not exclusive.
/// 3. The number of books on each shelf that `saved` and the changes give. A shelf whose
///    number differs from the list of the shelves lost a book that the changes do not
///    show: the read reads that shelf again. A book that the copy has on the shelf and the
///    shelf does not have left it. A book that left the shelf of its status left the
///    account. A shelf that is not exclusive and is gone from the list of the shelves
///    leaves each book without a request: the user deleted it. A shelf of a status that is
///    gone is read again.
///
/// It reads the whole list instead if `saved` is `None` or of another account, if the last
/// read of the whole list is [`FULL_READ_EVERY_MILLIS`] old, if the service gives no
/// counts of its shelves, or if the rereads would take more pages than the whole list.
///
/// A time of the service after `now` is no time in the copy
/// ([`RemoteBook::without_future_times`]): a last change of the year 9999 would stop each
/// later read of the changes before its first book.
pub fn read_library(
    service: &dyn SyncService,
    credentials: &Credentials,
    saved: Option<RemoteCopy>,
    now: Timestamp,
) -> Result<(RemoteCopy, LibraryRead), SyncError> {
    let account = service.account(credentials)?;
    let whole = |counts: Option<Vec<ShelfCount>>| -> Result<(RemoteCopy, LibraryRead), SyncError> {
        let counts = match counts {
            Some(counts) => Some(counts),
            None => counts_of(service, credentials)?,
        };
        let books = service
            .fetch_library(credentials)?
            .into_iter()
            .map(|b| b.without_future_times(now))
            .collect();
        Ok((
            RemoteCopy {
                account: account.clone(),
                books,
                shelf_counts: counts.as_deref().map(counted).unwrap_or_default(),
                full_read_at: now,
                read_at: now,
            },
            LibraryRead::Whole,
        ))
    };
    let Some(mut copy) = saved.filter(|s| {
        s.account == account && now.0.saturating_sub(s.full_read_at.0) < FULL_READ_EVERY_MILLIS
    }) else {
        return whole(None);
    };
    let Some(fresh) = counts_of(service, credentials)? else {
        return whole(None);
    };
    let since = copy
        .books
        .iter()
        .filter_map(|b| b.updated_at)
        .max()
        .map_or(Timestamp(i64::MIN), |t| {
            Timestamp(t.0.saturating_sub(CHANGES_OVERLAP_MILLIS))
        });
    for book in service.fetch_changed(credentials, since)? {
        copy.put(book.without_future_times(now));
    }

    let fresh_counted = counted(&fresh);
    let names: BTreeSet<String> = copy
        .shelf_counts
        .keys()
        .chain(fresh_counted.keys())
        .cloned()
        .collect();
    let mut reread = Vec::new();
    for name in names {
        let expected = copy.shelf_counts.get(&name).copied().unwrap_or(0);
        match fresh_counted.get(&name) {
            Some(&count) if count != expected => reread.push(name),
            Some(_) => {}
            // A shelf that is not exclusive and is gone from the list was deleted: each
            // book leaves it. A shelf of a status is never gone.
            None if name.parse::<ryn_api::ReadingStatus>().is_err() => {
                for book in &mut copy.books {
                    book.state.shelves.retain(|s| *s != name);
                }
            }
            None => reread.push(name),
        }
    }
    let total: u64 = fresh_counted
        .iter()
        .filter(|(name, _)| name.parse::<ryn_api::ReadingStatus>().is_ok())
        .map(|(_, count)| count)
        .sum();
    let reread_pages: u64 = reread
        .iter()
        .map(|name| pages(fresh_counted.get(name).copied().unwrap_or(0)))
        .sum();
    if reread_pages > pages(total) {
        return whole(Some(fresh));
    }
    for name in &reread {
        let on: HashMap<String, RemoteBook> = service
            .fetch_shelf(credentials, name)?
            .into_iter()
            .map(|b| (b.remote_id.clone(), b.without_future_times(now)))
            .collect();
        copy.books.retain_mut(|book| {
            if let Some(read) = on.get(&book.remote_id) {
                *book = read.clone();
                return true;
            }
            if book.state.status.is_some_and(|s| s.as_str() == name) {
                // Off the shelf of its status without a change: the book left the account.
                return false;
            }
            book.state.shelves.retain(|s| s != name);
            true
        });
        for (id, book) in on {
            if !copy.books.iter().any(|b| b.remote_id == id) {
                copy.books.push(book);
            }
        }
    }
    copy.shelf_counts = fresh_counted;
    copy.read_at = now;
    Ok((copy, LibraryRead::Changes { reread }))
}

#[cfg(test)]
#[path = "remote_copy_tests.rs"]
mod tests;
