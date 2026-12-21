//! The removals of books that wait for the end of their held toast (`docs/features.md`,
//! "Remove from library"; `docs/ui/components.md`, "The toast stack"). The books leave the
//! screen at once. The removal goes to the backend when the toast ends, and Undo drops it.
//! Until then, each list of the library and each page of a series leaves the books out.

use std::collections::HashSet;

use ryn_api::{BookId, BookRow, Facets, LibraryId, ReadingStatus, SeriesPage, SeriesPlace};

use crate::state::ViewState;

/// A removal of books of one library that waits for the end of its held toast.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingRemoval {
    pub key: u64,
    pub library: LibraryId,
    pub books: Vec<BookId>,
}

/// The pending removals of every library (`LibraryState::removing`). Book IDs belong to one
/// library: a removal hides its books only while its library shows.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Removing {
    pending: Vec<PendingRemoval>,
    /// The key of the last removal. Each removal has a new key.
    last_key: u64,
}

impl Removing {
    pub fn pending(&self) -> &[PendingRemoval] {
        &self.pending
    }

    /// The books of the pending removals of `library`. No books without a library.
    pub fn hidden(&self, library: Option<&LibraryId>) -> HashSet<BookId> {
        let Some(library) = library else {
            return HashSet::new();
        };
        self.pending
            .iter()
            .filter(|removal| &removal.library == library)
            .flat_map(|removal| removal.books.iter().copied())
            .collect()
    }

    fn add(&mut self, library: LibraryId, books: Vec<BookId>) -> u64 {
        self.last_key += 1;
        let key = self.last_key;
        self.pending.push(PendingRemoval {
            key,
            library,
            books,
        });
        key
    }

    fn drop_removal(&mut self, key: u64) {
        self.pending.retain(|removal| removal.key != key);
    }
}

/// `rows` without the books `gone`. A row of a series loses the books, and the next book of
/// the series gives the row its values if the book that gave them goes. A series with one
/// book left shows that book as its own row, as a list does. A series without books goes.
pub fn without_books(rows: Vec<BookRow>, gone: &HashSet<BookId>) -> Vec<BookRow> {
    if gone.is_empty() {
        return rows;
    }
    rows.into_iter()
        .filter_map(|row| row_without_books(row, gone))
        .collect()
}

fn row_without_books(mut row: BookRow, gone: &HashSet<BookId>) -> Option<BookRow> {
    let Some(mut group) = row.series_group.take() else {
        return (!gone.contains(&row.id)).then_some(row);
    };
    group.rows.retain(|book| !gone.contains(&book.id));
    if group.rows.len() <= 1 {
        return group.rows.pop();
    }
    if gone.contains(&row.id) {
        row = group.rows[0].clone();
    }
    if group.read.is_some() {
        let read = group
            .rows
            .iter()
            .filter(|book| book.status == Some(ReadingStatus::Read))
            .count();
        group.read = Some(read as u32);
    }
    row.series_group = Some(group);
    Some(row)
}

/// The page of a series without the books `gone`: their places go, and the counts of the
/// page go down. If the button of the page opened one of them, the page has no button until
/// it loads again.
pub fn page_without_books(page: &mut SeriesPage, gone: &HashSet<BookId>) {
    let mut books = 0u32;
    let mut read = 0u32;
    page.places.retain(|place| match place {
        SeriesPlace::Book { row, finished, .. } if gone.contains(&row.id) => {
            books += 1;
            read += u32::from(*finished);
            false
        }
        _ => true,
    });
    page.books = page.books.saturating_sub(books);
    if let Some(count) = page.read.as_mut() {
        *count = count.saturating_sub(read);
    }
    let next = page.next.as_ref().map(|next| next.book);
    if next.is_some_and(|book| gone.contains(&book)) {
        page.next = None;
    }
}

/// The counts of `facets` without the books of `rows` that `gone` names: the total, and the
/// count of the status of each such book.
fn uncount_rows(facets: &mut Facets, rows: &[BookRow], gone: &HashSet<BookId>) {
    for row in ryn_api::book_rows(rows).filter(|row| gone.contains(&row.id)) {
        facets.total = facets.total.saturating_sub(1);
        if let Some(status) = row.status
            && let Some((_, count)) = facets.statuses.iter_mut().find(|(s, _)| *s == status)
        {
            *count = count.saturating_sub(1);
        }
    }
}

impl ViewState {
    /// "Remove book" or "Remove books": `books` of `library` leave the screen at once, and
    /// the removal waits for the end of its held toast. Returns the key of the removal for
    /// [`Self::undo_removal`] and [`Self::end_removal`]. In the library that shows, the books
    /// leave the list (also the row of a series), the page of a series, and the selection,
    /// and the counts of the library go down. A removal in another library hides nothing.
    pub fn pend_removal(&mut self, library: LibraryId, books: Vec<BookId>) -> u64 {
        let shows = self.library.current.as_ref() == Some(&library);
        let gone: HashSet<BookId> = books.iter().copied().collect();
        let key = self.library.removing.add(library, books);
        if shows {
            self.hide_removed(&gone);
        }
        key
    }

    /// Undo of the removal `key`: it never goes to the backend. The next list shows its
    /// books again.
    pub fn undo_removal(&mut self, key: u64) {
        self.library.removing.drop_removal(key);
    }

    /// The backend answered the removal `key`. The next list shows what the backend has.
    pub fn end_removal(&mut self, key: u64) {
        self.library.removing.drop_removal(key);
    }

    /// The text of the held toast of the removal of `book`: "Removed “Middlemarch”.". The
    /// title comes from the page of the book, the list, or the page of a series.
    pub fn removed_book_text(&self, book: BookId) -> String {
        let detail = self
            .book
            .detail
            .as_ref()
            .filter(|detail| detail.row.id == book)
            .map(|detail| &detail.row);
        let listed = || ryn_api::book_rows(&self.library.rows).find(|row| row.id == book);
        let in_series = || {
            self.series
                .page
                .iter()
                .flat_map(|page| &page.places)
                .find_map(|place| match place {
                    SeriesPlace::Book { row, .. } if row.id == book => Some(row),
                    _ => None,
                })
        };
        let title = detail
            .or_else(listed)
            .or_else(in_series)
            .map_or("", |row| row.title.as_str());
        ryn_text::text!("book-removed-title", title = title)
    }

    /// The rows of a list of the library that shows, without the books of its pending
    /// removals. The total of `facets` goes down by those books.
    pub(crate) fn rows_without_removed(
        &self,
        rows: Vec<BookRow>,
        facets: &mut Facets,
    ) -> Vec<BookRow> {
        let gone = self.library.removing.hidden(self.library.current.as_ref());
        facets.total = facets.total.saturating_sub(gone.len() as u32);
        without_books(rows, &gone)
    }

    /// The counts of the status tabs (`query_facets`) of a list of the library that shows,
    /// without the books of `rows` that a pending removal hides.
    pub(crate) fn uncount_removed(&self, rows: &[BookRow], query_facets: &mut Facets) {
        let gone = self.library.removing.hidden(self.library.current.as_ref());
        uncount_rows(query_facets, rows, &gone);
    }

    /// A page of a series of the library that shows, without the books of its pending
    /// removals.
    pub(crate) fn page_without_removed(&self, page: &mut SeriesPage) {
        let gone = self.library.removing.hidden(self.library.current.as_ref());
        if !gone.is_empty() {
            page_without_books(page, &gone);
        }
    }

    /// The books `gone` of the library that shows leave the list, the page of a series, the
    /// selection, and the counts.
    fn hide_removed(&mut self, gone: &HashSet<BookId>) {
        if let Some(query_facets) = self.library.query_facets.as_mut() {
            uncount_rows(query_facets, &self.library.rows, gone);
        }
        let rows = std::mem::take(&mut self.library.rows);
        self.library.rows = without_books(rows, gone);
        self.library.rows_version += 1;
        let count = gone.len() as u32;
        self.library.facets.total = self.library.facets.total.saturating_sub(count);
        self.selection.retain(|book| !gone.contains(&book));
        if let Some(page) = self.series.page.as_mut() {
            page_without_books(page, gone);
        }
    }
}

#[cfg(test)]
#[path = "removing_tests.rs"]
mod tests;
