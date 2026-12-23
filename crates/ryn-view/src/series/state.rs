use ryn_api::{BookId, BookRow, LibraryId, SeriesPage, SeriesPlace};

use crate::asks::Asks;
use crate::state::{Screen, ViewState};

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SeriesState {
    pub name: Option<String>,
    pub page: Option<SeriesPage>,
    pub from_series: bool,
    pub(crate) asked: Asks,
}

/// Book IDs belong to one library: after a switch, a late page of a series of the same name must
/// not show.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeriesRequest {
    pub library: LibraryId,
    pub series: String,
    pub seq: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NextBook {
    pub book: BookId,
    pub readable: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeriesApplied {
    Stale,
    Shown { gone: bool },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeriesPageApplied {
    Stale,
    Shown { go: Option<Screen> },
}

impl SeriesState {
    pub fn load_request(&mut self, library: Option<LibraryId>) -> Option<SeriesRequest> {
        let library = library?;
        let series = self.name.clone()?;
        Some(SeriesRequest {
            library,
            series,
            seq: self.asked.ask(),
        })
    }

    pub fn apply_series(&mut self, asked: &SeriesRequest, page: SeriesPage) -> SeriesApplied {
        if !self.asked.is_latest(asked.seq) || self.name.as_deref() != Some(asked.series.as_str()) {
            return SeriesApplied::Stale;
        }
        let gone = page.books == 0;
        self.page = Some(page);
        SeriesApplied::Shown { gone }
    }

    pub fn next_request(&self) -> Option<NextBook> {
        let page = self.page.as_ref()?;
        let book = page.next.as_ref()?.book;
        let readable = page.places.iter().any(|place| {
            matches!(place, SeriesPlace::Book { row, .. } if row.id == book && row.readable)
        });
        Some(NextBook { book, readable })
    }
}

impl ViewState {
    pub fn open_series_page(&mut self, name: &str) {
        self.selection.clear();
        self.open_series(name);
    }

    pub fn apply_series_page(
        &mut self,
        asked: &SeriesRequest,
        mut page: SeriesPage,
    ) -> SeriesPageApplied {
        if self.library.current.as_ref() != Some(&asked.library) {
            return SeriesPageApplied::Stale;
        }
        self.page_without_removed(&mut page);
        match self.series.apply_series(asked, page) {
            SeriesApplied::Stale => SeriesPageApplied::Stale,
            SeriesApplied::Shown { gone } => SeriesPageApplied::Shown {
                go: (gone && self.screen == Screen::Series).then_some(Screen::Library),
            },
        }
    }

    pub fn reads_next(&self, next: NextBook) -> bool {
        next.readable && self.screen == Screen::Book
    }

    pub fn toggle_series_selection(&mut self, row: &BookRow) {
        let selected = self.row_selected(row);
        for book in row.book_ids() {
            if self.selection.contains(book) == selected {
                self.selection.toggle(book);
            }
        }
    }
}

#[cfg(test)]
#[path = "state_tests.rs"]
mod tests;
