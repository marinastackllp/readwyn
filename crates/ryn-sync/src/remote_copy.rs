use std::collections::{BTreeMap, BTreeSet, HashMap};

use ryn_api::{ServiceBookState, ServiceEdition, Timestamp};
use serde::{Deserialize, Serialize};

use crate::{BookState, Credentials, RemoteBook, SyncError, SyncService};

/// A change that the read of the changes cannot see lasts at most so long.
pub const FULL_READ_EVERY_MILLIS: i64 = 90 * 24 * 60 * 60 * 1000;

/// Two changes of one second, and a change that the service writes a moment late, are read again,
/// not lost.
pub const CHANGES_OVERLAP_MILLIS: i64 = 10 * 60 * 1000;

pub const BOOKS_PER_PAGE: u64 = 200;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShelfCount {
    pub name: String,
    pub books: u64,
    pub exclusive: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RemoteCopy {
    pub account: String,
    pub books: Vec<RemoteBook>,
    pub shelf_counts: BTreeMap<String, u64>,
    pub full_read_at: Timestamp,
    pub read_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LibraryRead {
    Whole,
    Changes { reread: Vec<String> },
}

fn counted_shelves(book: &RemoteBook) -> BTreeSet<String> {
    book.state
        .status
        .map(|s| s.as_str().to_owned())
        .into_iter()
        .chain(book.exclusive_shelf.clone())
        .chain(book.state.shelves.iter().cloned())
        .collect()
}

/// `GoodreadsService::fetch_library` drops a shelf with the name of a status that is not exclusive.
fn counted(counts: &[ShelfCount]) -> BTreeMap<String, u64> {
    counts
        .iter()
        .filter(|c| c.exclusive || c.name.parse::<ryn_api::ReadingStatus>().is_err())
        .map(|c| (c.name.clone(), c.books))
        .collect()
}

/// Without counts, the read reads the whole list, so only an error that stops the sync is an error
/// here.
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

fn pages(books: u64) -> u64 {
    books.div_ceil(BOOKS_PER_PAGE).max(1)
}

impl RemoteCopy {
    /// Only an exclusive shelf takes a book off the exclusive shelf that it is on. The counts are
    /// empty if the service gives no list of its shelves.
    pub fn takes_status(&self, status: ryn_api::ReadingStatus) -> bool {
        self.shelf_counts.is_empty() || self.shelf_counts.contains_key(status.as_str())
    }

    fn count_move(&mut self, before: Option<&RemoteBook>, after: Option<&RemoteBook>) {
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

    fn put(&mut self, book: RemoteBook) {
        match self
            .books
            .iter()
            .position(|b| b.remote_id == book.remote_id)
        {
            Some(i) => {
                let before = std::mem::replace(&mut self.books[i], book);
                let after = self.books[i].clone();
                self.count_move(Some(&before), Some(&after));
            }
            None => {
                self.count_move(None, Some(&book));
                self.books.push(book);
            }
        }
    }

    pub fn switched(&mut self, from: &str, to: &ServiceEdition) {
        if let Some(book) = self.books.iter_mut().find(|b| b.remote_id == from) {
            book.remote_id = to.id.clone();
            book.title = to.title.clone();
            book.isbn13 = to.isbn.clone();
        }
    }

    /// `updated_at` does not move: the next read of the changes reads the book again.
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
                exclusive_shelf: None,
                review_cut: false,
                read_count: 0,
                updated_at: None,
            },
        };
        let mut state = book.state.clone();
        state.status = pushed.status.or(state.status);
        state.shelves = pushed.shelves.clone();
        state.rating = pushed.rating;
        state.review = pushed.review.clone();
        state.review_spoilers = pushed.review_spoilers;
        state.read_at = pushed.read_at;
        self.put(RemoteBook {
            state,
            exclusive_shelf: book.exclusive_shelf.filter(|_| pushed.status.is_none()),
            ..book
        });
    }
}

/// The changes do not show a book that leaves a shelf that is not exclusive. The counts of the
/// shelves find it.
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

    // The books of an exclusive shelf that the user deleted or made normal can be on any other
    // shelf now, and the count of a shelf that only changed its kind is the same.
    let exclusive: BTreeSet<&str> = fresh
        .iter()
        .filter(|c| c.exclusive)
        .map(|c| c.name.as_str())
        .collect();
    let on_a_changed_shelf = |book: &RemoteBook| {
        let is_exclusive = |shelf: &String| exclusive.contains(shelf.as_str());
        book.exclusive_shelf
            .as_ref()
            .is_some_and(|s| !is_exclusive(s))
            || book.state.shelves.iter().any(is_exclusive)
    };
    if copy.books.iter().any(on_a_changed_shelf) {
        return whole(Some(fresh));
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
            None if name.parse::<ryn_api::ReadingStatus>().is_err() => {
                for book in &mut copy.books {
                    book.state.shelves.retain(|s| *s != name);
                }
            }
            None => reread.push(name),
        }
    }
    let total: u64 = fresh.iter().filter(|c| c.exclusive).map(|c| c.books).sum();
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
            if book.state.status.is_some_and(|s| s.as_str() == name)
                || book.exclusive_shelf.as_ref() == Some(name)
            {
                // Off its exclusive shelf without a change: the book left the account.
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
