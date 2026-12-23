use ryn_api::{ApiResult, Backend, BookId, ComicBook, ReaderBook, ReaderSettings, RenderChapter};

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
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReaderClosed {
    pub back_to_3d: bool,
    pub detail: Option<BookId>,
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
