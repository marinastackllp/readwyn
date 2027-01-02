use std::path::Path;
use std::sync::Arc;

use parking_lot::Mutex;
use ryn_api::{ApiError, ApiResult, BookDetail, BookId, ErrorKind, LibraryId};
use ryn_store::{Event, Store, StoreError};
use ryn_text::text;

use crate::config::Paths;
use crate::library_file::{LIBRARY_FILE, library_id, remove_left_mark};

/// Call it before each open of a store: the store would read the ratings of a library of an early
/// build as other ratings.
pub fn upgrade(paths: &Paths, id: &LibraryId, data_folder: &Path) -> Result<(), StoreError> {
    let backups = paths.upgrade_backups_folder();
    let cache = paths.cache_file(id);
    if let Some(backup) = ryn_store::upgrade::upgrade(data_folder, &cache, &backups, &library_id)? {
        log::info!("upgraded a library; its backup: {}", backup.display());
    }
    Ok(())
}

/// A close takes the slot out of the map of `Core` first, then closes it. A closed slot never holds
/// a store again.
pub struct LibrarySlot {
    pub store: Mutex<Option<Arc<StoreLock>>>,
    /// Set before the wait for the lock of the slot: an open that runs then sees it at its end and
    /// keeps no store.
    closed: std::sync::atomic::AtomicBool,
}

impl Default for LibrarySlot {
    fn default() -> LibrarySlot {
        LibrarySlot::new()
    }
}

impl LibrarySlot {
    pub fn new() -> LibrarySlot {
        LibrarySlot {
            store: Mutex::new(None),
            closed: std::sync::atomic::AtomicBool::new(false),
        }
    }

    pub fn is_closed(&self) -> bool {
        self.closed.load(std::sync::atomic::Ordering::SeqCst)
    }

    /// Never wait for the store under the lock of the slot.
    pub fn close(&self) {
        self.closed.store(true, std::sync::atomic::Ordering::SeqCst);
        let store = self.store.lock().take();
        if let Some(store) = store {
            store.close();
        }
    }
}

/// A `std` lock, because it poisons: a panic while a call holds it can leave a change half done,
/// and the next calls then get an error.
pub struct StoreLock {
    store: std::sync::Mutex<Store>,
    closed: std::sync::atomic::AtomicBool,
}

impl StoreLock {
    /// If the mark of an import that ended is still there at an append, the next start removes the
    /// library with the change.
    pub fn new(mut store: Store) -> StoreLock {
        store.set_before_append(|folder| {
            remove_left_mark(folder).map_err(|e| StoreError::io(&folder.join(LIBRARY_FILE), e))
        });
        StoreLock {
            store: std::sync::Mutex::new(store),
            closed: std::sync::atomic::AtomicBool::new(false),
        }
    }

    fn close(&self) {
        self.closed.store(true, std::sync::atomic::Ordering::SeqCst);
        if let Ok(store) = self.store.lock() {
            let _ = remove_left_mark(store.data_dir());
        }
    }
}

/// If the mark of the import does not go, the reads work, and only an append fails
/// ([`StoreLock::new`]).
pub fn lock_store(store: &StoreLock) -> ApiResult<std::sync::MutexGuard<'_, Store>> {
    let mut guard = lock_slot(&store.store)?;
    if store.closed.load(std::sync::atomic::Ordering::SeqCst) {
        return Err(libraries_closed());
    }
    let _ = remove_left_mark(guard.data_dir());
    guard.mend_cache().map_err(open_error)?;
    Ok(guard)
}

pub fn lock_slot<S>(store: &std::sync::Mutex<S>) -> ApiResult<std::sync::MutexGuard<'_, S>> {
    store
        .lock()
        // Not UI text: an error for developers: the library thread ended.
        .map_err(|_| ApiError::other("the library stopped after an error"))
}

pub fn libraries_closed() -> ApiError {
    ApiError::new(ErrorKind::Network, text!("core-libraries-moving"))
        .marked(ryn_api::ErrorMark::LibrariesClosed)
}

/// Only for a call that changed nothing: its client sends it again to the next holder. A call that
/// ran and then found the libraries closed gets [`libraries_closed`].
pub fn call_not_run() -> ApiError {
    ApiError::new(ErrorKind::Network, text!("core-call-not-run")).marked(ryn_api::ErrorMark::NotRun)
}

pub fn store_error(error: StoreError) -> ApiError {
    if let StoreError::Io { path, source } = &error {
        return ryn_api::fault::io_error(path, source);
    }
    if let Some(fault) = error.fault() {
        return fault.error();
    }
    // It also writes the cause to the log of the app.
    let message = error.message();
    match error {
        StoreError::Invalid(_) => ApiError::new(ErrorKind::Invalid, message),
        StoreError::Corrupt { .. } => damaged_library(),
        _ => ApiError::other(message),
    }
}

/// At an open, the store refuses only what the log holds, so the library is damaged.
/// Never `ErrorKind::Invalid`: another computer takes that kind as the refusal of its queued
/// change, and drops the change.
pub fn open_error(error: StoreError) -> ApiError {
    let error = store_error(error);
    if error.kind == ErrorKind::Invalid {
        return damaged_library();
    }
    error
}

pub fn damaged_library() -> ApiError {
    ApiError::other(text!("core-library-damaged"))
}

pub fn append(store: &mut Store, events: Vec<Event>) -> ApiResult<()> {
    store.append(events).map(|_| ()).map_err(store_error)
}

/// Nothing changes: a change of several libraries checks each of them before the first [`append`].
pub fn check_append(store: &Store) -> ApiResult<()> {
    let segment = store.current_segment();
    let folder = segment.parent().unwrap_or_else(|| store.data_dir());
    crate::fault_probe::probe_folder(folder)
        .or_else(|| crate::fault_probe::probe_file(segment))
        .map_or(Ok(()), |fault| Err(fault.error()))
}

pub fn reading_state(store: &Store, book: BookId) -> ApiResult<ryn_store::ReadingState> {
    store
        .cache()
        .reading_state(book)
        .map_err(store_error)?
        .ok_or_else(|| ApiError::not_found(text!("core-book-gone")))
}

/// A change that another Mac queued offline before a merge names the removed book. It goes to the
/// book that kept the highlights and bookmarks.
pub fn live_book(store: &Store, book: BookId) -> ApiResult<BookId> {
    let live = store.cache().end_of_merges(book).map_err(store_error)?;
    if store.cache().book_exists(live).map_err(store_error)? {
        return Ok(live);
    }
    Err(ApiError::not_found(text!("core-book-gone")))
}

pub fn detail_without_notes(store: &Store, book: BookId) -> ApiResult<BookDetail> {
    store
        .cache()
        .book_without_notes(book, store.blobs())
        .map_err(store_error)?
        .ok_or_else(|| ApiError::not_found(text!("core-book-gone")))
}

#[cfg(test)]
#[path = "store_upgrade_of_two_libraries_tests.rs"]
mod upgrade_of_two_libraries_tests;

#[cfg(test)]
#[path = "store_damaged_cache_tests.rs"]
mod damaged_cache_tests;

#[cfg(test)]
#[path = "store_unknown_faults_tests.rs"]
mod unknown_faults_tests;
