use std::sync::Arc;

use parking_lot::Mutex;
use ryn_api::{ApiResult, Backend, ComicBook, FileContent, ReaderBook, ReadingPosition};

use crate::book::BookTarget;
use crate::reader::place::{PositionRequest, save_position};

/// The place in a file whose add runs. The reader closes before or after the library has the book:
/// the later of [`Self::leave`] and [`Self::added`] gives the place to store.
#[derive(Debug, Clone, Default)]
pub struct PlaceOfAdd(Arc<Mutex<Add>>);

#[derive(Debug, Default)]
struct Add {
    stores_place: bool,
    is_shown: bool,
    left: Option<FileContent>,
    book: Option<BookTarget>,
}

impl PartialEq for PlaceOfAdd {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for PlaceOfAdd {}

impl PlaceOfAdd {
    pub fn begin(&self, stores_place: bool) {
        *self.0.lock() = Add {
            stores_place,
            is_shown: true,
            ..Add::default()
        };
    }

    pub fn show(&self) -> Option<FileContent> {
        let mut add = self.0.lock();
        add.is_shown = true;
        add.left.clone()
    }

    /// `file` has the place that the reader leaves. Without one, an earlier place stays.
    pub fn leave(&self, file: FileContent) -> Option<PlaceInAddedBook> {
        let mut add = self.0.lock();
        add.is_shown = false;
        if position_in(&file).is_some() {
            add.left = Some(file);
        }
        add.take_place()
    }

    pub fn added(&self, book: BookTarget) -> Option<PlaceInAddedBook> {
        let mut add = self.0.lock();
        add.book = Some(book);
        add.take_place()
    }
}

impl Add {
    /// One time for an add: at a quit, a reader leaves its file two times.
    fn take_place(&mut self) -> Option<PlaceInAddedBook> {
        if !self.stores_place || self.is_shown {
            return None;
        }
        let (Some(BookTarget { library, book }), Some(file)) = (&self.book, &self.left) else {
            return None;
        };
        let place = PlaceInAddedBook {
            place: PositionRequest {
                library: library.clone(),
                book: *book,
                position: position_in(file)?.clone(),
            },
            file: file.clone(),
        };
        self.stores_place = false;
        Some(place)
    }
}

fn position_in(file: &FileContent) -> Option<&ReadingPosition> {
    match file {
        FileContent::Book(book) => book.position.as_ref(),
        FileContent::Comic(comic) => comic.position.as_ref(),
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlaceInAddedBook {
    pub(crate) place: PositionRequest,
    file: FileContent,
}

impl PlaceInAddedBook {
    /// The library can have had the book before the add: its own place stays.
    pub fn store(&self, backend: &dyn Backend) -> ApiResult<()> {
        let PositionRequest { library, book, .. } = &self.place;
        let detail = backend.book(library, *book)?;
        let is_free = match &self.file {
            _ if has_progress(&detail) => false,
            FileContent::Comic(file) if detail.is_comic() => {
                comic_takes_place_of(&backend.comic_book(library, *book)?, file)
            }
            FileContent::Book(file) if !detail.is_comic() => {
                book_takes_place_of(&backend.reader_book(library, *book)?, file)
            }
            _ => false,
        };
        if is_free {
            save_position(backend, &self.place)
        } else {
            Ok(())
        }
    }
}

pub(super) fn has_progress(detail: &ryn_api::BookDetail) -> bool {
    detail.row.percent_read.is_some_and(|p| p > 0.0)
}

pub(crate) fn book_takes_place_of(book: &ReaderBook, file: &ReaderBook) -> bool {
    book.position.is_none()
        && book.chapters == file.chapters
        && book.chapter_lengths == file.chapter_lengths
}

pub(crate) fn comic_takes_place_of(comic: &ComicBook, file: &ComicBook) -> bool {
    comic.position.is_none() && comic.pages == file.pages
}

#[cfg(test)]
#[path = "place_tests.rs"]
mod tests;
