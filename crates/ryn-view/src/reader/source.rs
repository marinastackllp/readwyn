use std::path::PathBuf;

use ryn_api::{
    ApiResult, Backend, BookId, BookMatch, BookSearch, FileContent, FileId, LibraryId,
    MatchContext, OpenFile, ReaderBook, RenderChapter,
};

use ryn_text::text;

use super::model::{ReaderDoc, ReaderModel};
use crate::book::{BookTarget, UndoDelete, deleted_highlight_text};
use crate::failure::Failures;
use crate::opened::RunningAdd;
use crate::opened::place::{PlaceOfAdd, book_takes_place_of};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    Library(LibraryId),
    File(FileId),
}

impl Source {
    pub fn library(&self) -> Option<&LibraryId> {
        match self {
            Source::Library(library) => Some(library),
            Source::File(_) => None,
        }
    }

    pub fn chapter(
        &self,
        backend: &dyn Backend,
        book: BookId,
        index: u32,
    ) -> ApiResult<RenderChapter> {
        match self {
            Source::Library(library) => backend.reader_chapter(library, book, index),
            Source::File(file) => backend.file_chapter(*file, index),
        }
    }

    pub fn page(&self, backend: &dyn Backend, book: BookId, index: u32) -> ApiResult<PathBuf> {
        match self {
            Source::Library(library) => backend.comic_page(library, book, index),
            Source::File(file) => backend.file_page(*file, index),
        }
    }

    pub fn search(
        &self,
        backend: &dyn Backend,
        book: BookId,
        query: &str,
    ) -> ApiResult<BookSearch> {
        match self {
            Source::Library(library) => backend.search_book(library, book, query),
            Source::File(file) => backend.search_file(*file, query),
        }
    }

    pub fn contexts(
        &self,
        backend: &dyn Backend,
        book: BookId,
        matches: &[BookMatch],
    ) -> ApiResult<Vec<MatchContext>> {
        match self {
            Source::Library(library) => backend.match_contexts(library, book, matches),
            Source::File(file) => backend.file_contexts(*file, matches),
        }
    }

    pub fn close(&self, backend: &dyn Backend, book: BookId) -> ApiResult<()> {
        match self {
            Source::Library(library) => backend.close_reader(library, book),
            Source::File(file) => backend.close_file(*file),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddTarget {
    pub library: LibraryId,
    pub name: String,
    pub books: u32,
    pub current: bool,
}

impl AddTarget {
    pub fn ungrouped_books_text(&self) -> String {
        text!("reader-add-target-books", count = self.books)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutsideFile {
    pub id: FileId,
    pub copy: PathBuf,
    pub targets: Vec<AddTarget>,
    pub menu: bool,
    pub adding: bool,
    pub place: PlaceOfAdd,
}

impl OutsideFile {
    pub fn new(id: FileId, copy: PathBuf, targets: Vec<AddTarget>) -> OutsideFile {
        OutsideFile {
            id,
            copy,
            targets,
            menu: false,
            adding: false,
            place: PlaceOfAdd::default(),
        }
    }

    pub fn during(mut self, add: &RunningAdd) -> OutsideFile {
        self.adding = true;
        self.place = add.place.clone();
        self
    }

    pub fn running_add(&self, content: FileContent) -> RunningAdd {
        RunningAdd {
            file: OpenFile {
                id: self.id,
                copy: self.copy.clone(),
                content,
            },
            targets: self.targets.clone(),
            place: self.place.clone(),
        }
    }

    pub fn target(&self) -> Option<&AddTarget> {
        self.targets
            .iter()
            .find(|t| t.current)
            .or(self.targets.first())
    }

    pub fn button_text(&self) -> Option<String> {
        self.target()
            .map(|t| text!("reader-add-to-library", library = t.name.as_str()))
    }

    pub fn footer(&self) -> &'static str {
        if self.targets.is_empty() {
            text!("reader-file-place-not-saved")
        } else {
            text!("reader-file-place-not-saved-until-add")
        }
    }

    pub fn selection() -> &'static str {
        text!("reader-file-no-highlights")
    }

    pub fn bookmark() -> &'static str {
        text!("reader-file-no-bookmark-tip")
    }

    pub fn no_bookmarks() -> &'static str {
        text!("reader-file-no-bookmarks")
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Notice {
    pub text: String,
    pub error: bool,
    pub undo: Option<Box<UndoHighlight>>,
    pub after_error: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct UndoHighlight {
    pub delete: UndoDelete,
    pub chapter: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DeletedHighlight {
    pub target: BookTarget,
    pub chapter: u32,
    pub undo: Option<UndoDelete>,
}

impl Notice {
    pub fn info(message: impl Into<String>) -> Self {
        Notice {
            text: message.into(),
            error: false,
            undo: None,
            after_error: false,
        }
    }

    pub fn highlight_deleted(undo: Option<UndoDelete>, chapter: u32) -> Self {
        let text = deleted_highlight_text(undo.as_ref().map(|undo| &undo.annotation));
        Notice {
            undo: undo.map(|delete| Box::new(UndoHighlight { delete, chapter })),
            ..Notice::info(text)
        }
    }

    pub fn undo_failed(message: impl Into<String>, undo: Box<UndoHighlight>) -> Self {
        Notice {
            undo: Some(undo),
            ..Notice::failure(message)
        }
    }

    pub fn failure(message: impl Into<String>) -> Self {
        Notice {
            text: message.into(),
            error: true,
            undo: None,
            after_error: false,
        }
    }

    fn is_plain_failure(&self) -> bool {
        self.error && self.undo.is_none()
    }
}

#[derive(Debug, Clone, Default)]
pub struct Notices {
    shown: Option<Notice>,
    /// Without those whose Undo is in this book: each one waits with its button.
    failures: Failures,
    waiting: Vec<Notice>,
    failures_given: u64,
}

/// Without the count: it tells what came before, not what shows.
impl PartialEq for Notices {
    fn eq(&self, other: &Self) -> bool {
        (&self.shown, &self.failures, &self.waiting)
            == (&other.shown, &other.failures, &other.waiting)
    }
}

impl Notices {
    /// Another number means that a failure came, also with the same words.
    pub fn failures_given(&self) -> u64 {
        self.failures_given
    }

    pub fn shown(&self) -> Option<&Notice> {
        self.shown.as_ref()
    }

    pub fn show(&mut self, mut notice: Notice) {
        if notice.is_plain_failure() {
            self.failures.add(std::mem::take(&mut notice.text));
            notice.text = self.failures.text().unwrap_or_default();
        }
        self.cover(notice);
    }

    /// The library window has this failure with its Undo, and shows them after the book closes.
    pub fn show_failure_of_window(&mut self, error: &str) {
        self.failures.add_with_undo(error.to_owned(), None);
        self.cover(Notice::failure(self.failures.text().unwrap_or_default()));
    }

    fn cover(&mut self, notice: Notice) {
        let by_error = notice.error;
        self.failures_given += u64::from(by_error);
        if let Some(mut covered) = self.shown.replace(notice)
            && covered.undo.is_some()
            && (by_error || covered.error)
        {
            covered.after_error |= by_error;
            self.waiting.push(covered);
        }
    }

    pub fn end(&mut self) {
        let ended = self.shown.take();
        if ended.is_some_and(|notice| notice.is_plain_failure()) {
            self.failures.dismiss_shown();
        }
        self.show_waiting();
    }

    pub fn show_waiting(&mut self) -> bool {
        if self.shown.is_some() {
            return false;
        }
        let failures = self.failures.text().map(Notice::failure);
        self.shown = failures.or_else(|| self.waiting.pop());
        self.shown.is_some()
    }

    /// A toast that waits shows after the reply ([`Self::show_waiting`]), so that a second press
    /// does not take its Undo.
    pub fn take_undo(&mut self) -> Option<Box<UndoHighlight>> {
        self.shown.take_if(|notice| notice.undo.is_some())?.undo
    }

    /// Without those of an Undo ([`Self::take_undos`]), also of one that the window has.
    pub fn take_failures(&mut self) -> Failures {
        self.shown.take_if(|notice| notice.is_plain_failure());
        let mut failures = std::mem::take(&mut self.failures);
        failures.end_those_with_undo();
        failures
    }

    /// The Undo of [`Self::show_failure_of_window`] ended in the window.
    pub fn end_of_window(&mut self, error: &str) {
        self.failures.end_with_undo(error);
        if self.shown.as_ref().is_some_and(Notice::is_plain_failure) {
            self.shown = self.failures.text().map(Notice::failure);
            self.show_waiting();
        }
    }

    pub fn take_undos(&mut self) -> Vec<Notice> {
        let shown = self.shown.take_if(|notice| notice.undo.is_some());
        let mut undos = std::mem::take(&mut self.waiting);
        undos.extend(shown);
        undos
    }
}

impl From<Option<Notice>> for Notices {
    fn from(shown: Option<Notice>) -> Self {
        let mut notices = Notices::default();
        if let Some(notice) = shown {
            notices.show(notice);
        }
        notices
    }
}

pub fn device_place_notice(device: Option<ryn_api::DeviceKind>) -> Option<Notice> {
    device.map(|device| {
        Notice::info(text!(
            "reader-opened-at-device-place",
            device = device.maker()
        ))
    })
}

pub fn opened_from(library: &str) -> String {
    if library.to_lowercase().starts_with("my ") {
        return text!("reader-opened-from-own", library = library);
    }
    if library.to_lowercase().ends_with("library") {
        return text!("reader-opened-from-named", library = library);
    }
    text!("reader-opened-from", library = library)
}

pub fn other_files(count: usize) -> Option<String> {
    (count > 0).then(|| text!("reader-other-files", count = count))
}

impl ReaderDoc {
    pub fn is_adding(&self) -> bool {
        self.file.as_ref().is_some_and(|file| file.adding)
    }

    pub fn running_add(&self) -> Option<RunningAdd> {
        let file = self.file.as_ref()?;
        Some(file.running_add(FileContent::Book(self.book.clone())))
    }

    pub fn set_adding(&mut self, adding: bool) {
        if let Some(file) = &mut self.file {
            file.adding = adding;
            file.menu = false;
        }
    }

    pub fn start_add(&mut self) -> bool {
        if self.file.as_ref().is_none_or(|f| f.adding) {
            return false;
        }
        self.set_adding(true);
        true
    }
}

impl ReaderModel {
    pub fn shows_book(&self, library: &LibraryId, book: BookId) -> bool {
        self.doc.source.library() == Some(library) && self.doc.book.book == book
    }

    pub fn shows_file(&self, file: FileId) -> bool {
        self.doc.source == Source::File(file)
    }

    /// A book with a stored place opens anew: the place of the file must not overwrite it.
    pub fn attach(&mut self, library: LibraryId, book: ReaderBook, private: bool) -> bool {
        if !book_takes_place_of(&book, &self.doc.book) {
            return false;
        }
        self.doc.source = Source::Library(library);
        if let Some(file) = self.doc.file.take() {
            self.doc.spent_file = Some(file.id);
            self.place.order = file.place.attached();
        }
        self.doc.private = private;
        self.place.saved = book.position.clone();
        self.doc.book.book = book.book;
        self.doc.book.title = book.title;
        self.doc.book.position = book.position;
        self.doc.book.bookmarks = book.bookmarks;
        true
    }
}

#[cfg(test)]
#[path = "source_tests.rs"]
mod tests;
