use std::path::{Path, PathBuf};

use ryn_api::{ApiResult, Backend, BookId, ComicBook, ReaderBook, ReaderSettings, RenderChapter};

use crate::asks::Asks;
use crate::book::BookTarget;
use crate::state::{Screen, ViewState};

pub enum Opened {
    Book(ReaderBook, Option<FirstChapter>),
    Comic(ComicBook),
}

pub struct FirstChapter {
    pub index: u32,
    pub chapter: RenderChapter,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpenReaderStart {
    NoBook,
    Away,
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

impl ViewState {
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

    pub fn close_reader(&mut self) -> ReaderClosed {
        self.health.end_file_reviews();
        ReaderClosed {
            back_to_3d: self.screen == Screen::Library3d,
            detail: self.book.selected,
            notebook_books: self.screen == Screen::Notebook,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReaderClosed {
    pub back_to_3d: bool,
    pub detail: Option<BookId>,
    /// The Notebook shows again: its book list loads after the close stored a typed note.
    pub notebook_books: bool,
}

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
