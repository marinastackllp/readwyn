use ryn_api::{BookId, BookRow, SeriesPlace};

use crate::state::ViewState;

impl ViewState {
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
