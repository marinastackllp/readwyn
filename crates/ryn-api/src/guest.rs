use serde::{Deserialize, Serialize};

use crate::{
    BookDetail, BookQuery, BookRow, ComicBook, Facets, Filter, Library3dBook, ReaderBook,
    SeriesPage, SeriesPlace, SmartField, SmartShelf, SortKey, StatusFilter, series,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct GuestSees {
    pub status: bool,
    /// Also the date of the last read, the place in the book, and the bookmarks.
    pub progress: bool,
    pub rating: bool,
}

impl GuestSees {
    pub const ALL: GuestSees = GuestSees {
        status: true,
        progress: true,
        rating: true,
    };

    pub fn sorts(self, key: SortKey) -> bool {
        match key {
            SortKey::DateAdded | SortKey::Title | SortKey::Author => true,
            SortKey::Rating => self.rating,
            SortKey::PercentRead | SortKey::Recent => self.progress,
            // This order puts the books with the status Reading first.
            SortKey::LastRead => self.progress && self.status,
        }
    }

    pub fn sort_of(self, key: SortKey) -> SortKey {
        if self.sorts(key) {
            key
        } else {
            SortKey::DateAdded
        }
    }

    /// The books of a smart shelf tell the values that its rules use.
    fn shows_shelf(self, shelf: &SmartShelf) -> bool {
        shelf.rules.rules.iter().all(|rule| match rule.field {
            SmartField::Status => self.status,
            SmartField::LastRead => self.progress,
            SmartField::Rating => self.rating,
            _ => true,
        })
    }

    /// `shelves` holds each smart shelf of the library. `None`: no book matches.
    pub fn filter(self, filter: &Filter, shelves: &[SmartShelf]) -> Option<Filter> {
        let mut filter = filter.clone();
        if filter.highlighted {
            return None;
        }
        if !self.status {
            match filter.status.take() {
                Some(StatusFilter::Is(_)) => return None,
                Some(StatusFilter::NoStatus) | None => {}
            }
        }
        if !filter.smart_shelves.is_empty() {
            filter.smart_shelves.retain(|id| {
                let shelf = shelves.iter().find(|shelf| shelf.id == *id);
                shelf.is_some_and(|shelf| self.shows_shelf(shelf))
            });
            if filter.smart_shelves.is_empty() && filter.chosen_shelves().is_empty() {
                return None;
            }
        }
        Some(filter)
    }

    pub fn query(self, query: &BookQuery, shelves: &[SmartShelf]) -> Option<BookQuery> {
        Some(BookQuery {
            filter: self.filter(&query.filter, shelves)?,
            sort: self.sort_of(query.sort),
            ..*query
        })
    }

    pub fn facets(self, mut facets: Facets) -> Facets {
        if !self.status {
            facets.statuses.clear();
        }
        facets.smart_shelves.retain(|shelf| self.shows_shelf(shelf));
        facets
    }

    pub fn row(self, row: &mut BookRow) {
        if !self.status {
            row.status = None;
        }
        if !self.progress {
            row.percent_read = None;
            row.last_read = None;
        }
        if !self.rating {
            row.rating = None;
        }
        row.reviewed = false;
        row.highlights = 0;
        row.notes = 0;
        if let Some(group) = &mut row.series_group {
            group.rows.iter_mut().for_each(|row| self.row(row));
            group.read = self.finished(&group.rows);
        }
    }

    fn finished(self, rows: &[BookRow]) -> Option<u32> {
        (self.status || self.progress).then(|| series::finished_count(rows))
    }

    pub fn detail(self, mut detail: BookDetail) -> BookDetail {
        detail.guest_sees = Some(self);
        self.row(&mut detail.row);
        detail.review = None;
        detail.review_spoilers = false;
        detail.service_reviews.clear();
        detail.service_progress.clear();
        detail.reads.clear();
        detail.annotations.clear();
        detail.time_spent_seconds = None;
        detail.rest_of_book_estimate_seconds = None;
        detail.time_left_seconds = None;
        if !self.progress {
            detail.bookmarks.clear();
            if let Some(comic) = &mut detail.comic {
                comic.page = 1;
            }
        }
        detail
    }

    /// The reverse of [`GuestSees::detail`]: each value that it leaves out comes from `known`.
    pub fn with_known(self, mut detail: BookDetail, known: &BookDetail) -> BookDetail {
        if !self.status {
            detail.row.status = known.row.status;
        }
        if !self.progress {
            detail.row.percent_read = known.row.percent_read;
            detail.row.last_read = known.row.last_read;
            detail.bookmarks.clone_from(&known.bookmarks);
            if let (Some(comic), Some(known)) = (&mut detail.comic, &known.comic) {
                comic.page = known.page;
            }
        }
        if !self.rating {
            detail.row.rating = known.row.rating;
        }
        detail.row.reviewed = known.row.reviewed;
        detail.row.highlights = known.row.highlights;
        detail.row.notes = known.row.notes;
        detail.review.clone_from(&known.review);
        detail.review_spoilers = known.review_spoilers;
        detail.service_reviews.clone_from(&known.service_reviews);
        detail.service_progress.clone_from(&known.service_progress);
        detail.reads.clone_from(&known.reads);
        detail.annotations.clone_from(&known.annotations);
        detail.time_spent_seconds = known.time_spent_seconds;
        detail.rest_of_book_estimate_seconds = known.rest_of_book_estimate_seconds;
        detail.time_left_seconds = known.time_left_seconds;
        detail
    }

    /// The page is made again from the rows: the next book follows from their values.
    pub fn series_page(self, page: SeriesPage) -> SeriesPage {
        let books = page.places.into_iter().filter_map(|place| match place {
            SeriesPlace::Book { mut row, .. } => {
                self.row(&mut row);
                Some(row)
            }
            SeriesPlace::Missing { .. } => None,
        });
        let mut page = series::page(&page.name, books.collect());
        if !self.status && !self.progress {
            page.read = None;
        }
        page
    }

    pub fn library_3d_book(self, mut book: Library3dBook) -> Library3dBook {
        if !self.status {
            book.status = None;
        }
        if !self.progress {
            book.percent_read = None;
        }
        book
    }

    pub fn reader_book(self, mut book: ReaderBook) -> ReaderBook {
        if !self.progress {
            book.position = None;
            book.bookmarks.clear();
            book.opened_from_device = None;
        }
        book
    }

    pub fn comic_book(self, mut book: ComicBook) -> ComicBook {
        if !self.progress {
            book.position = None;
            book.bookmarks.clear();
        }
        book
    }
}

#[cfg(test)]
#[path = "guest_tests.rs"]
mod tests;
