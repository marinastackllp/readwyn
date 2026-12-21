//! The moves of the window that Stats starts or that change Stats: a reload after a change
//! of the library or of the Mac, a book of Books finished, and "All finished books".

use ryn_api::{BookId, Filter, LibraryId, StatusFilter};

use crate::state::{Screen, ViewState};

/// What the front end does for Stats after a change of the library or of the Mac, in the
/// order of the fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct StatsReload {
    /// The story closes: a Guest Mac has no Stats.
    pub close_story: bool,
    /// The window goes to the library: a Guest Mac has no Stats.
    pub leave: bool,
    pub load: bool,
}

impl ViewState {
    /// What Stats does after a change of the library or of the Mac. Without Stats, an open
    /// story closes and the screen Stats goes to the library. On the screen Stats, Stats
    /// count again.
    pub fn stats_reload(&self) -> StatsReload {
        if !self.shows_stats() {
            return StatsReload {
                close_story: self.stats.story.is_some(),
                leave: self.screen == Screen::Stats,
                load: false,
            };
        }
        StatsReload {
            load: self.screen == Screen::Stats,
            ..StatsReload::default()
        }
    }

    /// True if the toolbar of Stats shows the scope: "This library" (the current library) or
    /// "All libraries", which adds every library of the server together. The scope shows if
    /// the server has more than one library.
    pub fn stats_scope_shows(&self) -> bool {
        self.library.libraries.len() > 1
    }

    /// The library that the front end selects before it opens a book of Books finished.
    /// `None` if `library` is the current library.
    pub fn stats_book_library(&self, library: LibraryId) -> Option<LibraryId> {
        (self.library.current.as_ref() != Some(&library)).then_some(library)
    }

    /// Opens the book screen of `book`, the tile `tile` of Books finished: Back and Escape
    /// go back to Stats, and the tile takes the focus again, so that the reader keeps the
    /// place in Stats.
    pub fn open_book_from_stats(&mut self, book: BookId, tile: usize) {
        self.open_book(book);
        self.from_stats = true;
        self.stats.back_tile = Some(tile);
    }

    /// The window leaves the book screen for `screen` (`ViewState::go`): the way back to
    /// Stats ends. The tile that opened the book keeps its focus only if the window goes
    /// back to Stats.
    pub(crate) fn leave_stats_book(&mut self, screen: Screen) {
        if !(self.from_stats && screen == Screen::Stats) {
            self.stats.back_tile = None;
        }
        self.from_stats = false;
    }

    /// Goes to the library with only the books of `status`: "All finished books" of
    /// Books finished. Every other filter goes.
    pub fn library_with_status(&mut self, status: StatusFilter) {
        self.library.query.filter = Filter {
            status: Some(status),
            ..Filter::default()
        };
        self.go(Screen::Library);
    }
}

#[cfg(test)]
#[path = "nav_tests.rs"]
mod tests;
