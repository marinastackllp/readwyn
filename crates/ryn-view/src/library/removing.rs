use std::collections::HashSet;

use ryn_api::{BookId, BookRow, Facets, LibraryId, ReadingStats, SeriesPage, SeriesPlace};

use crate::library::actions::TabBooks;
use crate::state::ViewState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingRemoval {
    pub key: u64,
    pub library: LibraryId,
    pub books: Vec<BookId>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Removing {
    pending: Vec<PendingRemoval>,
    last_key: u64,
}

impl Removing {
    pub fn pending(&self) -> &[PendingRemoval] {
        &self.pending
    }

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
        group.read = Some(ryn_api::series::finished_count(&group.rows));
    }
    row.series_group = Some(group);
    Some(row)
}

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

fn uncount_finished(stats: &mut ReadingStats, removal: &PendingRemoval) {
    let mut books = 0u32;
    let mut paged = 0u32;
    let mut pages = 0u64;
    stats.finished.retain(|book| {
        let gone = book.library == removal.library && removal.books.contains(&book.row.id);
        if gone {
            books += 1;
            paged += u32::from(book.pages.is_some());
            pages += u64::from(book.pages.unwrap_or(0));
        }
        !gone
    });
    stats.finished_count = stats.finished_count.saturating_sub(books);
    stats.paged_books = stats.paged_books.saturating_sub(paged);
    stats.pages = stats.pages.saturating_sub(pages);
    // A finished book does not say if its words are counted.
    stats.counted_books = stats.counted_books.min(stats.finished_count);
}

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
    pub fn pend_removal(&mut self, library: LibraryId, books: Vec<BookId>) -> u64 {
        let shows = self.library.current.as_ref() == Some(&library);
        let gone: HashSet<BookId> = books.iter().copied().collect();
        let key = self.library.removing.add(library, books);
        if shows {
            self.hide_removed(&gone);
        }
        key
    }

    pub fn undo_removal(&mut self, key: u64) {
        self.library.removing.drop_removal(key);
    }

    pub fn end_removal(&mut self, key: u64) {
        let ended = self.library.removing.pending.iter().find(|r| r.key == key);
        if let Some(removal) = ended {
            let kept = self.stats.kept.iter_mut().map(|(_, stats)| stats);
            for stats in kept.chain(self.stats.stats.as_mut()) {
                uncount_finished(stats, removal);
            }
        }
        self.library.removing.drop_removal(key);
    }

    pub fn stats_without_removed(&self) -> Option<ReadingStats> {
        let mut stats = self.stats.stats.clone()?;
        for removal in self.library.removing.pending() {
            uncount_finished(&mut stats, removal);
        }
        Some(stats)
    }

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

    pub(crate) fn rows_without_removed(
        &self,
        rows: Vec<BookRow>,
        facets: &mut Facets,
    ) -> Vec<BookRow> {
        let gone = self.library.removing.hidden(self.library.current.as_ref());
        facets.total = facets.total.saturating_sub(gone.len() as u32);
        without_books(rows, &gone)
    }

    pub(crate) fn tab_books_without_removed(&self, mut books: TabBooks) -> TabBooks {
        let gone = self.library.removing.hidden(self.library.current.as_ref());
        books.retain(|book, _| !gone.contains(book));
        books
    }

    pub(crate) fn uncount_removed(&self, rows: &[BookRow], query_facets: &mut Facets) {
        let gone = self.library.removing.hidden(self.library.current.as_ref());
        uncount_rows(query_facets, rows, &gone);
    }

    pub(crate) fn page_without_removed(&self, page: &mut SeriesPage) {
        let gone = self.library.removing.hidden(self.library.current.as_ref());
        if !gone.is_empty() {
            page_without_books(page, &gone);
        }
    }

    fn hide_removed(&mut self, gone: &HashSet<BookId>) {
        if let Some(query_facets) = self.library.query_facets.as_mut() {
            uncount_rows(query_facets, &self.library.rows, gone);
        }
        if let Some(books) = self.library.tab_books.as_mut() {
            books.retain(|book, _| !gone.contains(book));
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
