use std::collections::HashMap;

use ryn_api::{ApiResult, Backend, BookId, ErrorKind, LibraryId};

use crate::book::{BookTarget, DetailRequest};
use crate::state::ViewState;

#[derive(Debug, Clone, Default)]
struct Saves {
    running: u32,
    /// The first load that read the book after its last save.
    fresh_from: u64,
    read: u64,
}

/// A page shows the details from before a save until it loads the book again.
#[derive(Debug, Clone, Default)]
pub(crate) struct DetailSaves(HashMap<LibraryId, HashMap<BookId, Saves>>);

impl DetailSaves {
    fn of(&self, library: &LibraryId, book: BookId) -> Option<&Saves> {
        self.0.get(library)?.get(&book)
    }

    fn of_mut(&mut self, of: &BookTarget) -> Option<&mut Saves> {
        self.0.get_mut(&of.library)?.get_mut(&of.book)
    }

    /// The new details of the page can be older than those of a load after `asked`.
    pub(crate) fn show_older(&mut self, of: &BookTarget, asked: u64) {
        if let Some(saves) = self.of_mut(of) {
            saves.read = saves.read.min(asked);
        }
    }
}

impl ViewState {
    pub fn begin_details_save(&mut self, library: &LibraryId, books: &[BookId]) {
        let of_library = self.book.detail_saves.0.entry(library.clone()).or_default();
        for book in books {
            of_library.entry(*book).or_default().running += 1;
        }
    }

    pub fn end_details_save<T>(
        &mut self,
        library: &LibraryId,
        books: &[BookId],
        result: &ApiResult<T>,
    ) {
        // The other computer can have stored a save whose answer did not come.
        let is_stored = match result {
            Ok(_) => true,
            Err(error) => error.kind == ErrorKind::Network,
        };
        let next = self.book.details_asked + 1;
        let of_library = self.book.detail_saves.0.entry(library.clone()).or_default();
        for book in books {
            let saves = of_library.entry(*book).or_default();
            saves.running = saves.running.saturating_sub(1);
            if is_stored {
                saves.fresh_from = next;
            }
        }
    }

    /// Call it if the library itself answered the load, not the offline copy.
    pub fn details_read(&mut self, asked: &DetailRequest) {
        if let Some(saves) = self.book.detail_saves.of_mut(&asked.target) {
            saves.read = asked.seq;
        }
    }

    /// A sheet that opens with old details sends the old values back.
    pub fn shows_old_details(&self, book: BookId) -> bool {
        let library = self.library.current.as_ref();
        library
            .and_then(|library| self.book.detail_saves.of(library, book))
            .is_some_and(|saves| saves.running > 0 || saves.read < saves.fresh_from)
    }
}

/// If the other computer is away, an answer comes from the offline copy, which does not have the
/// last save. The text says why.
pub fn why_only_a_copy(backend: &dyn Backend) -> Option<String> {
    let connection = backend.connection().ok()?;
    connection
        .is_unreachable()
        .then(|| connection.message.unwrap_or_default())
}

#[cfg(test)]
#[path = "saves_tests.rs"]
mod tests;
