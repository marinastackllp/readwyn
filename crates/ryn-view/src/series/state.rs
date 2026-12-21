//! The state of the page of a series.

use ryn_api::{BookId, BookRow, LibraryId, SeriesPage, SeriesPlace};

use crate::asks::Asks;
use crate::state::{Screen, ViewState};

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SeriesState {
    /// The series of the page of a series, while it shows or while the book screen came
    /// from it.
    pub name: Option<String>,
    pub page: Option<SeriesPage>,
    /// True while the book screen shows a book of the page of a series: its back button
    /// goes back to the page.
    pub from_series: bool,
    /// The loads of the page ([`SeriesRequest::seq`]).
    pub(crate) asked: Asks,
}

/// What [`super::actions::load_series`] asks for. `seq` numbers the load: the page takes
/// only the reply of the last load, of the library that shows. Book IDs belong to one
/// library, so the late page of a series of the same name in the library before a switch
/// must not show: its "Continue" would open the book with the same ID.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeriesRequest {
    pub library: LibraryId,
    pub series: String,
    pub seq: u64,
}

/// The book that the button of the page opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NextBook {
    pub book: BookId,
    /// True if the book is on the page and the reader can open it: the reader opens
    /// after the book screen.
    pub readable: bool,
}

/// What a front end does after [`SeriesState::apply_series`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeriesApplied {
    /// The reply is for a series that the page no longer shows. Nothing changed.
    Stale,
    /// The page has the reply. If `gone` is true, the series has no books, and the page
    /// goes back to the library.
    Shown { gone: bool },
}

/// What a front end does after [`ViewState::apply_series_page`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeriesPageApplied {
    /// The reply is for a series that the page no longer shows. Nothing changed.
    Stale,
    /// The page has the reply. With `go`, the window goes to that screen.
    Shown { go: Option<Screen> },
}

impl SeriesState {
    /// A new load of the page that the state names. Every earlier load is stale. `None`
    /// without a library or a series.
    pub fn load_request(&mut self, library: Option<LibraryId>) -> Option<SeriesRequest> {
        let library = library?;
        let series = self.name.clone()?;
        Some(SeriesRequest {
            library,
            series,
            seq: self.asked.ask(),
        })
    }

    /// Takes the page that `asked` loaded. Only the reply of the last load of the series
    /// that the page shows changes the page: after a switch of the library, the page of a
    /// series of the same name in the library before names the books of that library.
    pub fn apply_series(&mut self, asked: &SeriesRequest, page: SeriesPage) -> SeriesApplied {
        if !self.asked.is_latest(asked.seq) || self.name.as_deref() != Some(asked.series.as_str()) {
            return SeriesApplied::Stale;
        }
        let gone = page.books == 0;
        self.page = Some(page);
        SeriesApplied::Shown { gone }
    }

    /// The book that the button of the page opens. `None` without a page or without a
    /// next book.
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
    /// Opens the page of series `name`. The selection clears first.
    pub fn open_series_page(&mut self, name: &str) {
        self.selection.clear();
        self.open_series(name);
    }

    /// Takes the page that `asked` loaded ([`SeriesState::apply_series`]). The page of
    /// another library than the library that shows is stale. The books of a pending removal
    /// stay out (`crate::library::removing`). If the series has no books while its page
    /// shows, the window goes back to the library.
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

    /// True if the reader opens after the book screen of `next`: the book is readable, and
    /// the book screen shows it.
    pub fn reads_next(&self, next: NextBook) -> bool {
        next.readable && self.screen == Screen::Book
    }

    /// Cmd-click on the row of a series: each book of the series takes the opposite of the
    /// selection of the row. The row is selected if all its books are selected.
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
