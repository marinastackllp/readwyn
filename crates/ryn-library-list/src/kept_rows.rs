//! A list of 10,000 books takes 11 ms from the store; the query of its IDs takes 2 ms, and a copy
//! of the kept rows 1 ms.

use std::collections::HashMap;

use parking_lot::Mutex;
use ryn_api::{ApiResult, BookId, BookQuery, BookRow, Filter, LibraryId};
use ryn_store::{BookScope, Store};

use ryn_host::store::store_error;

#[derive(Default)]
pub struct KeptRows(Mutex<Option<Kept>>);

struct Kept {
    library: LibraryId,
    version: u64,
    rows: HashMap<BookId, BookRow>,
}

pub struct ToKeep {
    library: LibraryId,
    version: u64,
}

impl KeptRows {
    /// The caller gives the [`ToKeep`] to [`KeptRows::keep`] outside the lock of the store.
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
            // The list has its size at once: a list that grows leaves the freed blocks in the
            // memory of the app.
            let mut list = Vec::with_capacity(ids.len());
            list.extend(ids.iter().map_while(|id| rows.get(id).cloned()));
            if list.len() == ids.len() {
                return Ok((list, None));
            }
        }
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

    /// Two threads: in the macOS VM, after a pause, the copy of 10,000 rows took 7 ms of the first
    /// list.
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

fn all_books(query: &BookQuery, scope: &BookScope) -> bool {
    query.filter == Filter::default() && scope.is_empty()
}

#[cfg(any(test, feature = "test-support"))]
pub mod doors {
    use super::{Kept, KeptRows};

    pub struct Held(Option<Kept>);

    pub fn take(rows: &KeptRows) -> Held {
        Held(rows.0.lock().take())
    }

    pub fn put_back(rows: &KeptRows, held: Held) {
        *rows.0.lock() = held.0;
    }

    pub fn are_kept(rows: &KeptRows) -> bool {
        rows.0.lock().is_some()
    }
}
