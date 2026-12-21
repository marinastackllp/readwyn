//! The book screen before the reply of its detail: the title, the authors, and the cover
//! of the row that a list of the window already has. Only the detail area waits.

use ryn_api::{BookId, BookRow, SeriesPlace};

use crate::state::ViewState;

impl ViewState {
    /// The row of the selected book while the book screen waits for its detail: the row of
    /// the list of the library (also a book inside a group of a series, `ryn_api::book_rows`),
    /// else of the page of a series. `None` once the detail of the selected book is in (the
    /// screen then draws the detail), with no selected book, or if no list of the window has
    /// the book (the screen then draws only the skeleton).
    ///
    /// After the page of a series, the rows of the Notebook and the books finished of Stats
    /// in the current library give the row too.
    pub fn opening_row(&self) -> Option<&BookRow> {
        let book = self.book.selected?;
        if self.book.detail.as_ref().is_some_and(|d| d.row.id == book) {
            return None;
        }
        self.listed_row(book)
            .or_else(|| self.series_row(book))
            .or_else(|| self.notebook.books.iter().find(|row| row.id == book))
            .or_else(|| self.finished_row(book))
    }

    fn listed_row(&self, book: BookId) -> Option<&BookRow> {
        ryn_api::book_rows(&self.library.rows).find(|row| row.id == book)
    }

    fn series_row(&self, book: BookId) -> Option<&BookRow> {
        self.series
            .page
            .as_ref()?
            .places
            .iter()
            .find_map(|place| match place {
                SeriesPlace::Book { row, .. } if row.id == book => Some(row),
                _ => None,
            })
    }

    /// A book finished of Stats can be of another library: book IDs belong to one library.
    fn finished_row(&self, book: BookId) -> Option<&BookRow> {
        let current = self.library.current.as_ref()?;
        self.stats
            .stats
            .as_ref()?
            .finished
            .iter()
            .find(|f| &f.library == current && f.row.id == book)
            .map(|f| &f.row)
    }
}

#[cfg(test)]
#[path = "loading_tests.rs"]
mod tests;
