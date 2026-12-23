//! The store of a library as the calls use it: the slot and the lock of the store that
//! `Core` keeps for each library, the errors of a step of the store, and the reads and the
//! appends on a `Store` that need no `Core`.

use std::path::Path;
use std::sync::Arc;

use parking_lot::Mutex;
use ryn_api::{ApiError, ApiResult, BookDetail, BookId, ErrorKind, LibraryId};
use ryn_store::{Event, Store, StoreError};
use ryn_text::text;

use crate::config::Paths;
use crate::library_file::{LIBRARY_FILE, library_id, remove_left_mark};

/// Upgrades the library `id` in `data_folder` if an early test build wrote it
/// (`ryn_store::upgrade`). `Core` calls it before each open of a store: the store would read
/// the ratings of such a library as other ratings.
pub fn upgrade(paths: &Paths, id: &LibraryId, data_folder: &Path) -> Result<(), StoreError> {
    let backups = paths.upgrade_backups_folder();
    let cache = paths.cache_file(id);
    if let Some(backup) = ryn_store::upgrade::upgrade(data_folder, &cache, &backups, &library_id)? {
        log::info!("upgraded a library; its backup: {}", backup.display());
    }
    Ok(())
}

/// The place of the store of one library in `Core::stores`. A call that opens the store
/// holds only the lock of this slot: a call of the same library waits for that open and
/// gets the same store, and a call of another library does not wait (`Core::store`).
///
/// A close takes the slot out of the map first, then closes it. A closed slot never holds
/// a store again: the next call of the library makes a new slot.
pub struct LibrarySlot {
    /// The store of the library, after its open. The open holds this lock.
    pub store: Mutex<Option<Arc<StoreLock>>>,
    /// Set by [`LibrarySlot::close`] before it waits for the lock of the slot: an open that
    /// runs then sees it at its end and keeps no store.
    closed: std::sync::atomic::AtomicBool,
}

impl Default for LibrarySlot {
    fn default() -> LibrarySlot {
        LibrarySlot::new()
    }
}

impl LibrarySlot {
    /// An empty slot that is not closed.
    pub fn new() -> LibrarySlot {
        LibrarySlot {
            store: Mutex::new(None),
            closed: std::sync::atomic::AtomicBool::new(false),
        }
    }

    /// True once [`LibrarySlot::close`] ran.
    pub fn is_closed(&self) -> bool {
        self.closed.load(std::sync::atomic::Ordering::SeqCst)
    }

    /// Closes the slot and its store. It waits for an open that runs, then for the call
    /// that holds the store. It never waits for the store under the lock of the slot.
    pub fn close(&self) {
        self.closed.store(true, std::sync::atomic::Ordering::SeqCst);
        let store = self.store.lock().take();
        if let Some(store) = store {
            store.close();
        }
    }
}

/// The lock of the store of a library. It stays a `std` lock, unlike the locks of small
/// state: a panic while a call holds it can leave a change half done, so the next calls
/// get an error from [`lock_store`] and do not work on that store.
///
/// `Core::close_all` closes it: a call that took the store before and locks it after
/// gets an error, so no change goes into a store whose log another process may write.
/// The check for deadlocks of the test builds (`ryn_test_rules::deadlock`) does not see this lock.
pub struct StoreLock {
    store: std::sync::Mutex<Store>,
    closed: std::sync::atomic::AtomicBool,
}

impl StoreLock {
    /// The lock of `store`, not closed. Each append to the store first removes the mark of an
    /// import that ended, if it is still there (`remove_left_mark`): else the next start
    /// removes the library with the change.
    pub fn new(mut store: Store) -> StoreLock {
        store.set_before_append(|folder| {
            remove_left_mark(folder).map_err(|e| StoreError::io(&folder.join(LIBRARY_FILE), e))
        });
        StoreLock {
            store: std::sync::Mutex::new(store),
            closed: std::sync::atomic::AtomicBool::new(false),
        }
    }

    /// Closes the store, and waits until the call that holds its lock ends. The mark of an
    /// import that ended goes, if it is still there (`remove_left_mark`).
    fn close(&self) {
        self.closed.store(true, std::sync::atomic::Ordering::SeqCst);
        if let Ok(store) = self.store.lock() {
            let _ = remove_left_mark(store.data_dir());
        }
    }
}

/// Locks the store of a library. A store that a panic poisoned gives an error of the
/// call, and a store that `Core::close_all` closed gives [`libraries_closed`]. The mark of an
/// import that ended goes, if it is still there (`remove_left_mark`). If it does not go, the
/// reads of the store work, and only an append fails ([`StoreLock::new`]).
pub fn lock_store(store: &StoreLock) -> ApiResult<std::sync::MutexGuard<'_, Store>> {
    let guard = lock_slot(&store.store)?;
    if store.closed.load(std::sync::atomic::Ordering::SeqCst) {
        return Err(libraries_closed());
    }
    let _ = remove_left_mark(guard.data_dir());
    Ok(guard)
}

/// Locks a slot of a store (the slot of the store of My Words). A slot that a panic
/// poisoned gives an error of the call.
pub fn lock_slot<S>(store: &std::sync::Mutex<S>) -> ApiResult<std::sync::MutexGuard<'_, S>> {
    store
        .lock()
        // Not UI text: an error for developers: the library thread ended.
        .map_err(|_| ApiError::other("the library stopped after an error"))
}

/// The error of a call that reaches the libraries while this process does not hold them:
/// the switch "Readwyn server" moves them to the background server or back. The client
/// sends the call again to the process that holds them (`Client::recover_host`). The
/// server of a process that gave up the libraries refuses a change of its files with it.
pub fn libraries_closed() -> ApiError {
    ApiError::new(ErrorKind::Network, text!("core-libraries-moving"))
        .marked(ryn_api::ErrorMark::LibrariesClosed)
}

/// The error of a call that a server refused before it ran, because the server drains to
/// give up the libraries (`Server::drain`). The call changed nothing, so its client sends it
/// again to the next holder. A call that ran and then found the libraries closed gets
/// [`libraries_closed`] instead: it may have done a part of its work.
pub fn call_not_run() -> ApiError {
    ApiError::new(ErrorKind::Network, text!("core-call-not-run")).marked(ryn_api::ErrorMark::NotRun)
}

/// The error of a call for an error of the store: the message of a fault of the computer,
/// else the words of the store.
pub fn store_error(error: StoreError) -> ApiError {
    // A fault of the computer gives its message.
    if let Some(fault) = error.fault() {
        return ApiError::new(ErrorKind::Io, fault.message());
    }
    let kind = match error {
        StoreError::Io { .. } => ErrorKind::Io,
        StoreError::Invalid(_) => ErrorKind::Invalid,
        _ => ErrorKind::Other,
    };
    ApiError::new(kind, error.to_string())
}

/// The error of a store that does not open: never `ErrorKind::Invalid`. Another computer takes
/// that kind as the refusal of its queued change, and drops the change.
pub fn open_error(error: StoreError) -> ApiError {
    let mut error = store_error(error);
    if error.kind == ErrorKind::Invalid {
        error.kind = ErrorKind::Other;
    }
    error
}

/// Appends `events` to the log of `store`.
pub fn append(store: &mut Store, events: Vec<Event>) -> ApiResult<()> {
    store.append(events).map(|_| ()).map_err(store_error)
}

/// The reading state of `book`. A book that is gone gives `core-book-gone`.
pub fn reading_state(store: &Store, book: BookId) -> ApiResult<ryn_store::ReadingState> {
    store
        .cache()
        .reading_state(book)
        .map_err(store_error)?
        // Another window or another copy of the app can remove the book that this one shows.
        .ok_or_else(|| ApiError::not_found(text!("core-book-gone")))
}

/// `book`, or the book that kept its highlights and bookmarks when a merge of Library
/// health removed it (`Cache::end_of_merges`), after each merge of a chain. A call that stores,
/// changes, or removes a highlight or a bookmark of a removed book, or saves a word of it to
/// My Words, acts on the kept book. A change that another Mac queued offline before the
/// merge names the removed book, so it reaches the kept book when its queue goes.
pub fn live_book(store: &Store, book: BookId) -> ApiResult<BookId> {
    let live = store.cache().end_of_merges(book).map_err(store_error)?;
    if store.cache().book_exists(live).map_err(store_error)? {
        return Ok(live);
    }
    // Not UI text: an error for developers: the app names only a book of the list.
    Err(ApiError::not_found(format!("no book {book}")))
}

/// The detail of `book` without its annotations and bookmarks
/// (`Cache::book_without_notes`): the files, the title, and the page count. A call on
/// one highlight or one chapter reads this, so its cost does not grow with the
/// highlights of the book.
pub fn detail_without_notes(store: &Store, book: BookId) -> ApiResult<BookDetail> {
    store
        .cache()
        .book_without_notes(book, store.blobs())
        .map_err(store_error)?
        // Not UI text: an error for developers: the app names only a book of the list.
        .ok_or_else(|| ApiError::not_found(format!("no book {book}")))
}

#[cfg(test)]
#[path = "store_upgrade_of_two_libraries_tests.rs"]
mod upgrade_of_two_libraries_tests;
