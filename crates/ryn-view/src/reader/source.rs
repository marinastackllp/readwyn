//! What a reader reads: a book of a library, or a book file outside every library
//! (`docs/reading/reader.md`, "A book file from the desktop").
//!
//! A file is no library. The reader asks [`Source`] for what it reads; a change of
//! reading data needs a library ([`Source::library`]), so that no such call exists for a
//! file.

use std::path::PathBuf;

use ryn_api::{
    ApiResult, Backend, BookId, BookMatch, BookSearch, FileId, LibraryId, MatchContext, ReaderBook,
    RenderChapter,
};

use ryn_text::text;

use super::model::{ReaderDoc, ReaderModel};
use crate::book::{UndoDelete, deleted_highlight_text};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    Library(LibraryId),
    File(FileId),
}

impl Source {
    /// The library of a book of a library. A file has none, and no call that changes
    /// reading data.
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

    /// Releases the book. A file goes with its copy.
    pub fn close(&self, backend: &dyn Backend, book: BookId) -> ApiResult<()> {
        match self {
            Source::Library(library) => backend.close_reader(library, book),
            Source::File(file) => backend.close_file(*file),
        }
    }
}

/// A library that can take a file: a line of the menu "Add to".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddTarget {
    pub library: LibraryId,
    pub name: String,
    pub books: u32,
    /// The library that the window shows. The button adds to it.
    pub current: bool,
}

impl AddTarget {
    /// The book count of the line: "1 book", "412 books". The menu does not group the
    /// digits.
    pub fn ungrouped_books_text(&self) -> String {
        text!("reader-add-target-books", count = self.books)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutsideFile {
    pub id: FileId,
    /// The copy in the cache folder: the file that an add adds.
    pub copy: PathBuf,
    /// The libraries that can take the book. Without one, the bar has no add button.
    pub targets: Vec<AddTarget>,
    pub menu: bool,
    /// An add runs: the button takes no click.
    pub adding: bool,
}

impl OutsideFile {
    pub fn new(id: FileId, copy: PathBuf, targets: Vec<AddTarget>) -> OutsideFile {
        OutsideFile {
            id,
            copy,
            targets,
            menu: false,
            adding: false,
        }
    }

    /// The library of the button: the current library, else the first that can take it.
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

    /// The text of the selection popover in the place of the colours.
    pub fn selection() -> &'static str {
        text!("reader-file-no-highlights")
    }

    /// The tooltip of the bookmark button, which is off.
    pub fn bookmark() -> &'static str {
        text!("reader-file-no-bookmark-tip")
    }

    /// The empty list of bookmarks.
    pub fn no_bookmarks() -> &'static str {
        text!("reader-file-no-bookmarks")
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Notice {
    pub text: String,
    pub error: bool,
    /// The highlight that Undo of the toast brings back (`ReaderHighlightDeleted.dc.html`).
    pub undo: Option<Box<UndoHighlight>>,
    /// The toast of an error covered this toast before ([`Notices::show`]).
    pub after_error: bool,
}

/// What Undo of the toast of the reader restores after a delete of a highlight.
#[derive(Debug, Clone, PartialEq)]
pub struct UndoHighlight {
    pub delete: UndoDelete,
    /// The chapter of the highlight: the reader reads it again after the Undo.
    pub chapter: u32,
}

impl Notice {
    /// The toast of a step that ended, or of a fact.
    pub fn info(message: impl Into<String>) -> Self {
        Notice {
            text: message.into(),
            error: false,
            undo: None,
            after_error: false,
        }
    }

    /// The toast after a delete of a highlight of `chapter`, with the words of the Notebook.
    /// `undo` is `None` if the library did not list the highlight: the toast has no Undo then.
    pub fn highlight_deleted(undo: Option<UndoDelete>, chapter: u32) -> Self {
        let text = deleted_highlight_text(undo.as_ref().map(|undo| &undo.annotation));
        Notice {
            undo: undo.map(|delete| Box::new(UndoHighlight { delete, chapter })),
            ..Notice::info(text)
        }
    }

    /// The toast after an Undo that failed: it keeps the Undo, so that the user can try again.
    pub fn undo_failed(message: impl Into<String>, undo: Box<UndoHighlight>) -> Self {
        Notice {
            undo: Some(undo),
            ..Notice::failure(message)
        }
    }

    /// The toast of a step of the reader that stopped: a bookmark, a highlight, the place,
    /// or Listen (`ReaderError.dc.html`, `ComicReaderError.dc.html`). `message` says what
    /// happened and what to do (`docs/ui/text.md`, "Messages of failure").
    pub fn failure(message: impl Into<String>) -> Self {
        Notice {
            text: message.into(),
            error: true,
            undo: None,
            after_error: false,
        }
    }
}

/// The toast of the reader, and the toasts whose Undo waits under it. A failure never destroys
/// data (`docs/process.md`, "The data of the user"), so each new toast goes through
/// [`Notices::show`], which keeps the Undo that it covers. The window follows the same rule
/// (`crate::book::BookState::undo_toast_replaced`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Notices {
    shown: Option<Notice>,
    /// Oldest first. Each one has an Undo.
    waiting: Vec<Notice>,
}

impl Notices {
    /// The toast that shows.
    pub fn shown(&self) -> Option<&Notice> {
        self.shown.as_ref()
    }

    /// Shows `notice` in the place of the toast that shows. The Undo of that toast waits if
    /// `notice` is an error, or if the Undo itself failed before. Else it ends with its toast.
    pub fn show(&mut self, notice: Notice) {
        let by_error = notice.error;
        if let Some(mut covered) = self.shown.replace(notice)
            && covered.undo.is_some()
            && (by_error || covered.error)
        {
            covered.after_error |= by_error;
            self.waiting.push(covered);
        }
    }

    /// The toast that shows ended by its time, or the user closed it: its Undo ends too, and
    /// the newest toast that waits shows.
    pub fn end(&mut self) {
        self.shown = None;
        self.show_waiting();
    }

    /// If no toast shows, the newest toast that waits shows. Returns true if one does.
    pub fn show_waiting(&mut self) -> bool {
        if self.shown.is_some() {
            return false;
        }
        self.shown = self.waiting.pop();
        self.shown.is_some()
    }

    /// The press of Undo: takes what it restores, and the toast goes. A toast that waits shows
    /// after the reply ([`Self::show_waiting`]), so that a second press does not take its Undo.
    pub fn take_undo(&mut self) -> Option<Box<UndoHighlight>> {
        self.shown.take_if(|notice| notice.undo.is_some())?.undo
    }

    /// The book closes: takes each toast with an Undo, oldest first, for the window.
    pub fn take_undos(&mut self) -> Vec<Notice> {
        let shown = self.shown.take_if(|notice| notice.undo.is_some());
        let mut undos = std::mem::take(&mut self.waiting);
        undos.extend(shown);
        undos
    }
}

impl From<Option<Notice>> for Notices {
    fn from(shown: Option<Notice>) -> Self {
        Notices {
            shown,
            waiting: Vec::new(),
        }
    }
}

/// "Opened at your place from Kindle.": the notice of a book that opens at the progress of a
/// sync of `device`, not at the place of the reader (`ReaderBook::opened_from_device`).
pub fn device_place_notice(device: Option<ryn_api::DeviceKind>) -> Option<Notice> {
    device.map(|device| {
        Notice::info(text!(
            "reader-opened-at-device-place",
            device = device.maker()
        ))
    })
}

/// "Opened from your Classics library." A library whose name says "library" keeps it
/// once: "Opened from your Home library.", "Opened from My library."
pub fn opened_from(library: &str) -> String {
    // The sentence does not repeat a word of the name that the user gave the library.
    if library.to_lowercase().starts_with("my ") {
        return text!("reader-opened-from-own", library = library);
    }
    if library.to_lowercase().ends_with("library") {
        return text!("reader-opened-from-named", library = library);
    }
    text!("reader-opened-from", library = library)
}

/// The sentence for the other files of a double click on several files.
pub fn other_files(count: usize) -> Option<String> {
    (count > 0).then(|| text!("reader-other-files", count = count))
}

impl ReaderDoc {
    /// Marks the add of the file as running or not, and closes the menu "Add to". The
    /// reader stays open while the review of matching books or an add runs.
    pub fn set_adding(&mut self, adding: bool) {
        if let Some(file) = &mut self.file {
            file.adding = adding;
            file.menu = false;
        }
    }

    /// Starts the add of the file. It returns false while an add runs, and for a book of a
    /// library: nothing changes then.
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

    /// The file is now `book` of `library`: the bar becomes the bar of a book of a
    /// library, the place stays, and it is saved from now on. It returns false if the book
    /// reads another file than the file that shows, or if it has a stored place ("Add to
    /// that book" of a book that the user read): nothing changes then, and the front end
    /// opens the book anew at its stored place. The place of the file must not overwrite it.
    pub fn attach(&mut self, library: LibraryId, book: ReaderBook, private: bool) -> bool {
        if book.chapters != self.doc.book.chapters
            || book.chapter_lengths != self.doc.book.chapter_lengths
            || book.position.is_some()
        {
            return false;
        }
        self.doc.source = Source::Library(library);
        self.doc.spent_file = self.doc.file.take().map(|file| file.id);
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
