//! The rows of the library list that the core keeps (`docs/storage.md`, "The kept rows of
//! the library list").
//!
//! A list of 10,000 books reads each row of `books` and of its lists: 11 ms in the VM, and
//! two to three times more when the app shares the CPUs. The query of the IDs of the same
//! list takes 2 ms, and a copy of 10,000 kept rows 1 ms. So after a list of all books, the
//! core keeps the rows, and a new sort, filter, or search reads only the IDs of its books.
//! After a change, the core reads again only the rows of the books that the store names
//! (`Store::books_changed_since`).
//!
//! - A list of all books (no filter, no search, no scope of the core) keeps its rows,
//!   without the thumbnails, at the version of the store.
//! - The next list reads only the IDs of its books in its order, and copies the kept rows of
//!   these books. The rows and the IDs come from one statement of SQL (`list_sql`), so the
//!   two lists give the same books in the same order.
//! - After a change, the store names the books that each version changed
//!   (`Store::books_changed_since`). The core reads again only the rows of those books
//!   (`Cache::book_rows`). A removed book has no row.
//! - A record without a book (a device, a word, a smart shelf, a mark of Library Health)
//!   changes no row, and names no book.
//! - A change that can touch any book names no books: a merge, a catch-up from the log, a
//!   rebuild of the cache, and a version older than the last 64 changes (`KEPT_CHANGES`). The
//!   kept rows then go, and the next list of all books keeps new rows.
//! - A change that names the same books as the change before it merges into that change
//!   (`Changes::push`). Reason: a reading writes a change of its book at each stop on a page.
//!   Without the merge, a reading of a few minutes fills the 64 changes, and the list after
//!   the close reads every row again. A version inside a merged change still names exactly
//!   the books that changed after it (`the_many_changes_of_one_reading_name_its_book`).
//! - The core copies the rows to keep after the store lock ([`KeptRows::keep`]). Two threads
//!   copy one half of the rows each. At the same time, the facets count the rows, and the
//!   genres and tags of the library count on another thread (`library_labels` of `ryn-stats`),
//!   because the facets call after the first list needs them. Reason: in the macOS VM, after
//!   a pause, the copy, the facets, and the genres and tags each take milliseconds of the
//!   first switch to the library.
//! - The core keeps the rows of one library only. A list of another library replaces them.
//! - Each list of the rows, of the thumbnails (`covers::known_paths`), and of the listed
//!   books of the view (`ViewState::set_rows`) gets its full size at once, and
//!   `ryn_api::book_rows_mut` allocates nothing. Reason: a list that grows copies itself at
//!   each doubling, and each list after a close of the reader left freed blocks of all sizes.
//!   In the macOS VM, these blocks raised the resident memory of the app at each visit of the
//!   screens (`docs/engine/performance.md`, "Growth from the first to the third visit").
//! - The test `the_kept_rows_follow_each_change_of_a_book` compares the list from the kept
//!   rows with the list of the store after each kind of change.

use std::collections::HashMap;

use parking_lot::Mutex;
use ryn_api::{ApiResult, BookId, BookQuery, BookRow, Filter, LibraryId};
use ryn_store::{BookScope, Store};

use ryn_host::store::store_error;

/// The rows of all books of one library at a store version, without their thumbnails.
/// Only the library of the last list: a second library would hold its rows for nothing
/// while the user looks at the first.
#[derive(Default)]
pub struct KeptRows(Mutex<Option<Kept>>);

struct Kept {
    library: LibraryId,
    version: u64,
    rows: HashMap<BookId, BookRow>,
}

/// A list of all books that the store read: [`KeptRows::keep`] keeps its rows.
pub struct ToKeep {
    library: LibraryId,
    version: u64,
}

impl KeptRows {
    /// The rows of `query` in its order: the kept rows of the books of the query if the
    /// core keeps the rows of the library, else the rows that the store reads. If the
    /// store read a list of all books, the caller keeps its rows for the next list with
    /// the [`ToKeep`] ([`KeptRows::keep`]), outside the lock of the store.
    pub fn list(
        &self,
        library: &LibraryId,
        store: &Store,
        query: &BookQuery,
        scope: &BookScope,
    ) -> ApiResult<(Vec<BookRow>, Option<ToKeep>)> {
        let mut kept = self.0.lock();
        let current = match kept.as_mut().map(|k| k.update(library, store)) {
            Some(Some(rows)) => Some(rows?),
            _ => None,
        };
        if let Some(rows) = current {
            let ids = store
                .cache()
                .list_book_ids_scoped(query, scope)
                .map_err(store_error)?;
            // Each book of the query is a book of the library: a missing row would be a
            // fault of the kept rows, and the store's own list answers then. The list has
            // its size at once: a list that grows copies itself and leaves the freed blocks
            // in the memory of the app.
            let mut list = Vec::with_capacity(ids.len());
            list.extend(ids.iter().map_while(|id| rows.get(id).cloned()));
            if list.len() == ids.len() {
                return Ok((list, None));
            }
        }
        // The kept rows are of another library or of an older version, or they miss a
        // book: they go.
        *kept = None;
        let rows = store
            .cache()
            .list_books_scoped(query, scope, store.blobs())
            .map_err(store_error)?;
        let to_keep = all_books(query, scope).then(|| ToKeep {
            library: library.clone(),
            version: store.version(),
        });
        Ok((rows, to_keep))
    }

    /// Keeps a copy of `rows`, the rows of the list of `to_keep`. Two threads copy one half
    /// of the rows each. Reason: in the macOS VM, after a pause, the copy of 10,000 rows
    /// took 7 ms of the first list of the library (`docs/storage.md`, "The kept rows of the
    /// library list").
    pub fn keep(&self, to_keep: ToKeep, rows: &[BookRow]) {
        let copy = |rows: &[BookRow]| -> Vec<(BookId, BookRow)> {
            rows.iter().map(|row| (row.id, row.clone())).collect()
        };
        let (front, back) = rows.split_at(rows.len() / 2);
        let (front, back) = std::thread::scope(|scope| {
            let front = scope.spawn(|| copy(front));
            let back = copy(back);
            let front = front
                .join()
                .unwrap_or_else(|panic| std::panic::resume_unwind(panic));
            (front, back)
        });
        let mut copied = HashMap::with_capacity(rows.len());
        copied.extend(front);
        copied.extend(back);
        let mut kept = self.0.lock();
        // Another list can have kept the rows of a later version in the meantime.
        if kept
            .as_ref()
            .is_some_and(|k| k.library == to_keep.library && k.version > to_keep.version)
        {
            return;
        }
        *kept = Some(Kept {
            library: to_keep.library,
            version: to_keep.version,
            rows: copied,
        });
    }
}

impl Kept {
    /// The kept rows at the version of `store`: `None` if they are of another library, or
    /// if the store does not know which books changed.
    fn update(
        &mut self,
        library: &LibraryId,
        store: &Store,
    ) -> Option<ApiResult<&HashMap<BookId, BookRow>>> {
        if self.library != *library {
            return None;
        }
        let changed = store.books_changed_since(self.version)?;
        if !changed.is_empty() {
            let books: Vec<BookId> = changed.into_iter().collect();
            let rows = match store.cache().book_rows(&books, store.blobs()) {
                Ok(rows) => rows,
                Err(error) => return Some(Err(store_error(error))),
            };
            // A removed book has no row now.
            for book in &books {
                self.rows.remove(book);
            }
            self.rows.extend(rows.into_iter().map(|row| (row.id, row)));
        }
        self.version = store.version();
        Some(Ok(&self.rows))
    }
}

/// True if `query` lists every book of the library, as the kept rows need.
fn all_books(query: &BookQuery, scope: &BookScope) -> bool {
    query.filter == Filter::default() && scope.is_empty()
}

/// The doors of the test of the kept rows in `ryn-core` (`hosts/library_list_kept_rows_tests.rs`):
/// the private state of [`KeptRows`].
#[cfg(any(test, feature = "test-support"))]
pub mod doors {
    use super::{Kept, KeptRows};

    /// The kept rows that [`take`] took out.
    pub struct Held(Option<Kept>);

    /// Takes the kept rows out, so that the next list reads the store.
    pub fn take(rows: &KeptRows) -> Held {
        Held(rows.0.lock().take())
    }

    /// Puts back the kept rows that [`take`] took out.
    pub fn put_back(rows: &KeptRows, held: Held) {
        *rows.0.lock() = held.0;
    }

    /// True if the core keeps the rows of a library.
    pub fn are_kept(rows: &KeptRows) -> bool {
        rows.0.lock().is_some()
    }
}
