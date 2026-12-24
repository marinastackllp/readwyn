use ryn_api::{BookId, Filter, LibraryId, StatusFilter};

use crate::state::{Screen, ViewState};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct StatsReload {
    pub close_story: bool,
    pub leave: bool,
    pub load: bool,
}

impl ViewState {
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

    pub fn stats_scope_shows(&self) -> bool {
        self.library.libraries.len() > 1
    }

    pub fn stats_book_library(&self, library: LibraryId) -> Option<LibraryId> {
        (self.library.current.as_ref() != Some(&library)).then_some(library)
    }

    pub fn stats_entry_library(&self, libraries: &[LibraryId]) -> Option<LibraryId> {
        let current = self.library.current.as_ref();
        if libraries.iter().any(|l| Some(l) == current) {
            return None;
        }
        libraries.first().cloned()
    }

    pub fn open_book_from_stats(&mut self, book: BookId, tile: usize) {
        self.open_book(book);
        self.from_stats = true;
        self.stats.back_tile = Some(tile);
    }

    pub(crate) fn leave_stats_book(&mut self, screen: Screen) {
        if !(self.from_stats && screen == Screen::Stats) {
            self.stats.back_tile = None;
        }
        self.from_stats = false;
    }

    pub fn library_with_status(&mut self, status: StatusFilter) {
        self.library.query.filter = Filter {
            status: Some(status),
            ..Filter::default()
        };
        self.sync.only_on_device = false;
        self.go(Screen::Library);
    }
}

#[cfg(test)]
#[path = "nav_tests.rs"]
mod tests;
