use std::sync::Arc;

use parking_lot::Mutex;
use ryn_api::reading_place::percent_at;
use ryn_api::{
    ApiResult, Backend, BookDetail, ComicBook, ErrorKind, FileContent, ReaderBook, ReadingPosition,
    comic_percent,
};

use crate::book::BookTarget;
use crate::open_stores::{OpenStore, OpenStores};
use crate::reader::place::{PositionRequest, change_of_place, place_not_saved, save_position};
use crate::store_order::StoreOrder;

/// The place in a file whose add runs. The reader closes before or after the library has the book:
/// the later of [`Self::leave`] and [`Self::added`] gives the place to store.
#[derive(Debug, Clone, Default)]
pub struct PlaceOfAdd(Arc<Shared>);

#[derive(Debug, Default)]
struct Shared {
    add: Mutex<Add>,
    /// The lock of `add` never waits for the backend: the main thread takes it.
    order: StoreOrder,
}

#[derive(Debug, Default)]
struct Add {
    stores_place: bool,
    book: Option<AddedBook>,
    left: Option<FileContent>,
    given: Option<ReadingPosition>,
    stored: Vec<FileContent>,
}

#[derive(Debug, Clone)]
struct AddedBook {
    target: BookTarget,
    is_new: bool,
}

impl PartialEq for PlaceOfAdd {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for PlaceOfAdd {}

impl PlaceOfAdd {
    pub fn begin(&self, stores_place: bool) {
        *self.0.add.lock() = Add {
            stores_place,
            ..Add::default()
        };
    }

    pub fn left(&self) -> Option<FileContent> {
        self.0.add.lock().left.clone()
    }

    /// `file` has the place that the reader leaves. Without one, an earlier place stays.
    pub fn leave(&self, file: FileContent) -> Option<PlaceInAddedBook> {
        if position_in(&file).is_some() {
            self.0.add.lock().left = Some(file);
        }
        self.give()
    }

    pub fn added(&self, target: BookTarget, is_new: bool) -> Option<PlaceInAddedBook> {
        self.0.add.lock().book = Some(AddedBook { target, is_new });
        self.give()
    }

    /// At a quit, a reader leaves its file two times: the same place goes only one time.
    fn give(&self) -> Option<PlaceInAddedBook> {
        let mut add = self.0.add.lock();
        let position = position_in(add.left.as_ref()?)?.clone();
        let BookTarget { library, book } = add.book.as_ref()?.target.clone();
        if !add.stores_place || add.given.as_ref() == Some(&position) {
            return None;
        }
        add.given = Some(position.clone());
        Some(PlaceInAddedBook {
            place: PositionRequest {
                library,
                book,
                position,
            },
            of: self.clone(),
        })
    }

    /// The reader stores its place itself from now on. Its stores take the order of this place, so
    /// that a store that still runs here does not end after a newer one.
    pub fn attached(&self) -> StoreOrder {
        self.0.add.lock().stores_place = false;
        self.0.order.clone()
    }

    /// The stores that wait for one that runs all take the newest place.
    fn store(&self, backend: &dyn Backend) -> ApiResult<()> {
        self.0.order.hold(|| {
            let (book, left, stored) = {
                let add = self.0.add.lock();
                let (Some(book), Some(left), true) = (&add.book, &add.left, add.stores_place)
                else {
                    return Ok(());
                };
                (book.clone(), left.clone(), add.stored.clone())
            };
            if stored.last().and_then(position_in) == position_in(&left) {
                return Ok(());
            }
            let result = store_place(backend, &book, &left, &stored);
            let mut add = self.0.add.lock();
            match result {
                Ok(true) => add.stored.push(left),
                Ok(false) => {}
                Err(_) => add.given = None,
            }
            result.map(drop)
        })
    }

    /// The library can change while a reader opens the book, so this reads it again. No store of
    /// this add runs meanwhile.
    pub(super) fn read_in(
        &self,
        backend: &dyn Backend,
        target: &BookTarget,
        file: &FileContent,
    ) -> ApiResult<InLibrary> {
        self.0.order.hold(|| {
            let stored = self.0.add.lock().stored.clone();
            let mut found = read_in_library(backend, target, file, &stored)?;
            let has_place = position_in(&found.content).is_some();
            if !has_place && matches!(found.takes_place, Ok(false)) {
                // The progress that decided can be newer than the content.
                found.content = read_as(backend, target, file)?;
            }
            Ok(found)
        })
    }
}

pub(super) struct InLibrary {
    pub content: FileContent,
    pub takes_place: ApiResult<bool>,
}

/// False if the library has a place of its own, or if the book has another text.
fn store_place(
    backend: &dyn Backend,
    book: &AddedBook,
    left: &FileContent,
    stored: &[FileContent],
) -> ApiResult<bool> {
    let Some(position) = position_in(left) else {
        return Ok(false);
    };
    let found = read_in_library(backend, &book.target, left, stored);
    let takes = match found.and_then(|found| found.takes_place) {
        // The offline queue still takes the place.
        Err(error) if book.is_new && error.kind == ErrorKind::Network => true,
        takes => takes.map_err(place_not_saved)?,
    };
    if takes {
        let BookTarget { library, book } = book.target.clone();
        save_position(
            backend,
            &PositionRequest {
                library,
                book,
                position: position.clone(),
            },
        )?;
    }
    Ok(takes)
}

fn read_in_library(
    backend: &dyn Backend,
    target: &BookTarget,
    left: &FileContent,
    stored: &[FileContent],
) -> ApiResult<InLibrary> {
    let content = read_as(backend, target, left)?;
    let position = position_in(&content);
    let is_own = stored.last().is_some_and(|last| {
        is_same_text(&content, last)
            && match position {
                Some(_) => position_in(last) == position,
                None => gives_no_place(stored),
            }
    });
    let takes_place = if is_own || position.is_some() || !is_same_text(&content, left) {
        Ok(is_own)
    } else {
        let is_comic = matches!(left, FileContent::Comic(_));
        let detail = backend.book(&target.library, target.book);
        detail.map(|detail| !has_progress(&detail) && detail.is_comic() == is_comic)
    };
    Ok(InLibrary {
        content,
        takes_place,
    })
}

fn read_as(
    backend: &dyn Backend,
    target: &BookTarget,
    file: &FileContent,
) -> ApiResult<FileContent> {
    let BookTarget { library, book } = target;
    match file {
        FileContent::Book(_) => backend.reader_book(library, *book).map(FileContent::Book),
        FileContent::Comic(_) => backend.comic_book(library, *book).map(FileContent::Comic),
    }
}

fn is_same_text(book: &FileContent, file: &FileContent) -> bool {
    match (book, file) {
        (FileContent::Book(book), FileContent::Book(file)) => book_has_text_of(book, file),
        (FileContent::Comic(comic), FileContent::Comic(file)) => comic.pages == file.pages,
        _ => false,
    }
}

/// A store of the start of a book gives no percent: after its end, the book stays read and opens
/// without a place. A comic then opens at its first page.
fn gives_no_place(stored: &[FileContent]) -> bool {
    let last = stored.iter().rev().find(|file| !is_start_of_book(file));
    last.is_some_and(is_at_end)
}

fn is_start_of_book(file: &FileContent) -> bool {
    let FileContent::Book(book) = file else {
        return false;
    };
    let position = book.position.as_ref();
    position.is_some_and(|at| {
        at.offset == 0 && at.block <= 1 && book.chapters.first() == Some(&at.chapter)
    })
}

fn is_at_end(file: &FileContent) -> bool {
    match file {
        FileContent::Book(book) => book.position.as_ref().is_some_and(|position| {
            let chapter = book.chapters.iter().position(|c| *c == position.chapter);
            chapter.is_some_and(|chapter| {
                percent_at(&book.chapter_lengths, chapter as u32, position.offset) >= 100
            })
        }),
        FileContent::Comic(comic) => {
            let page = comic.page_of(comic.position.as_ref());
            comic_percent(page, comic.pages.len()).is_some_and(|percent| percent >= 100.0)
        }
    }
}

fn position_in(file: &FileContent) -> Option<&ReadingPosition> {
    match file {
        FileContent::Book(book) => book.position.as_ref(),
        FileContent::Comic(comic) => comic.position.as_ref(),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaceInAddedBook {
    pub(crate) place: PositionRequest,
    of: PlaceOfAdd,
}

impl PlaceInAddedBook {
    pub fn begin(self, stores: &OpenStores) -> OpenStore<ApiResult<()>> {
        let place = change_of_place(&self.place.library, self.place.book);
        stores.begin_change(place, move |backend| self.store(backend))
    }

    pub fn store(&self, backend: &dyn Backend) -> ApiResult<()> {
        self.of.store(backend)
    }
}

pub(super) fn has_progress(detail: &BookDetail) -> bool {
    detail.row.percent_read.is_some_and(|p| p > 0.0)
}

pub(crate) fn book_takes_place_of(book: &ReaderBook, file: &ReaderBook) -> bool {
    book.position.is_none() && book_has_text_of(book, file)
}

fn book_has_text_of(book: &ReaderBook, file: &ReaderBook) -> bool {
    book.chapters == file.chapters && book.chapter_lengths == file.chapter_lengths
}

pub(crate) fn comic_takes_place_of(comic: &ComicBook, file: &ComicBook) -> bool {
    comic.position.is_none() && comic.pages == file.pages
}

#[cfg(test)]
#[path = "place_tests.rs"]
mod tests;
