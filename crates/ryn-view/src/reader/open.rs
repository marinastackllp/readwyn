//! The action that opens the selected book in the reader or the page reader.

use std::path::{Path, PathBuf};

use ryn_api::{ApiResult, Backend, BookId, ComicBook, ReaderBook, ReaderSettings, RenderChapter};

use crate::asks::Asks;
use crate::book::BookTarget;
use crate::state::{Screen, ViewState};

/// What the backend opened: a book for the reader, or a comic for the page reader.
pub enum Opened {
    /// The book, and the chapter that the reader shows first, if its read succeeded.
    Book(ReaderBook, Option<FirstChapter>),
    Comic(ComicBook),
}

/// The chapter that the reader shows first, read in the same call as the book: the reader
/// shows it without a second call to the backend (`docs/engine/performance.md`, "Open
/// reader").
pub struct FirstChapter {
    pub index: u32,
    pub chapter: RenderChapter,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpenReaderStart {
    /// No library or no selected book: nothing changes.
    NoBook,
    /// The book is not available offline: the toast says so.
    Away,
    /// The front end stops the speech of the Words view, and then opens this book. A
    /// private reading saves nothing: the reader takes `private` when it shows
    /// ([`ViewState::apply_prepared_reader`]), not the choice of a later open.
    Open { target: BookTarget, private: bool },
}

/// The opens of books and files for the reader: an answer can come after a later open.
#[derive(Debug, Clone, Default)]
pub struct ReaderOpens {
    asks: Asks,
    /// What the last open waits for.
    waiting: Option<Opening>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Opening {
    Book(BookTarget),
    File(PathBuf),
}

impl ReaderOpens {
    pub fn ask(&mut self, target: BookTarget) -> u64 {
        self.waiting = Some(Opening::Book(target));
        self.asks.ask()
    }

    /// A second double click on the file that opens has the number of the first one: the
    /// backend gives the content of the file only once.
    pub fn ask_file(&mut self, path: &Path) -> u64 {
        let file = Opening::File(path.to_owned());
        if self.waiting.as_ref() == Some(&file) {
            return self.asks.last();
        }
        self.waiting = Some(file);
        self.asks.ask()
    }

    /// False if the answer of the open `seq` came too late.
    pub fn answer(&mut self, seq: u64) -> bool {
        let latest = self.asks.is_latest(seq);
        if latest {
            self.waiting = None;
        }
        latest
    }

    pub fn waits_for(&self, target: &BookTarget) -> bool {
        matches!(&self.waiting, Some(Opening::Book(book)) if book == target)
    }
}

// These methods span the library, book, server, health, and notices components.
impl ViewState {
    /// Starts to open the selected book. A private reading saves nothing. On a Guest Mac
    /// every reading is private.
    pub fn begin_open_reader(&mut self, private: bool) -> OpenReaderStart {
        let Some(target) = self.book_target() else {
            return OpenReaderStart::NoBook;
        };
        if self.book_away(target.book) {
            let text = match self.book.detail.as_ref() {
                Some(d) => ryn_text::text!("reader-open-away", title = d.row.title.as_str()),
                None => ryn_text::text!("reader-open-away-no-title").to_owned(),
            };
            self.notices.info(text);
            return OpenReaderStart::Away;
        }
        let private = private || self.reads_privately();
        self.book.private_reading = private;
        OpenReaderStart::Open { target, private }
    }

    /// A reader or a page reader closed. A review of its file ends with the reader, because
    /// the file goes.
    pub fn close_reader(&mut self) -> ReaderClosed {
        self.health.end_file_reviews();
        ReaderClosed {
            back_to_3d: self.screen == Screen::Library3d,
            detail: self.book.selected,
            notebook_books: self.screen == Screen::Notebook,
        }
    }
}

/// What the front end runs after a reader closes, in this order, before it refreshes the
/// library.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReaderClosed {
    /// The 3D library shows again.
    pub back_to_3d: bool,
    /// The book whose detail loads again: its highlights and its progress may have changed.
    pub detail: Option<BookId>,
    /// The Notebook shows again: its book list loads after the close stored a typed note.
    pub notebook_books: bool,
}

/// Opens the book as a comic if one of its files is a comic archive, and reads the settings
/// of the reader. For a book it also reads the chapter that the reader shows first. A
/// private reading leaves no trace on the server.
pub fn open_reader_with(
    backend: &dyn Backend,
    target: &BookTarget,
    private: bool,
) -> ApiResult<(Opened, ReaderSettings)> {
    let comic = backend
        .book(&target.library, target.book)?
        .row
        .formats
        .iter()
        .any(|f| f.is_comic());
    let opened = if comic {
        Opened::Comic(if private {
            backend.open_comic_privately(&target.library, target.book)?
        } else {
            backend.open_comic(&target.library, target.book)?
        })
    } else {
        let book = if private {
            backend.open_reader_privately(&target.library, target.book)?
        } else {
            backend.open_reader(&target.library, target.book)?
        };
        // A failed read gives no first chapter: the reader then reads it and shows the
        // error.
        let index = super::model::start_chapter(&book);
        let first = backend
            .reader_chapter(&target.library, target.book, index)
            .ok()
            .map(|chapter| FirstChapter { index, chapter });
        Opened::Book(book, first)
    };
    Ok((opened, backend.reader_settings()?))
}

#[cfg(test)]
#[path = "open_tests.rs"]
mod tests;
