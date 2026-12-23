//! A book file from the desktop: what a front end does with a file that the system gave it,
//! and the add of a file that the reader shows. The backend decides which library has the file.

pub mod actions;

use std::path::PathBuf;

use ryn_api::{
    AddReport, BookId, BookLink, ComicBook, FileId, FileOpening, LibraryId, OpenFile, ReaderBook,
    ReaderSettings,
};

use crate::reader::source::{self, AddTarget};
use crate::state::{Screen, ViewState};

fn finish_review() -> &'static str {
    ryn_text::text!("opened-finish-review")
}
fn no_pages() -> &'static str {
    ryn_text::text!("opened-no-pages")
}

/// What the open of one file needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenFileRequest {
    pub path: PathBuf,
    pub current: Option<LibraryId>,
    /// True if a file outside every library can go to a library: the reply has the targets.
    pub can_add: bool,
}

/// What a double click on book files does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpenFileStart {
    /// The file does not open. The front end says the text as an error.
    Refused(String),
    /// The file opens. `more` is the sentence for the other files of the double click.
    Open {
        request: OpenFileRequest,
        more: Option<String>,
    },
}

/// The reply of `actions::open_book_files`.
#[derive(Debug, Clone, PartialEq)]
pub struct OpenFileAnswer {
    pub opening: Result<FileOpening, String>,
    pub targets: Vec<AddTarget>,
    pub settings: ReaderSettings,
}

/// What the front end runs after the answer of `actions::open_book_files`.
#[derive(Debug, Clone, PartialEq)]
pub enum FileOpened {
    /// The file does not open. The front end says the text as an error.
    Failed(String),
    /// A library has the file: the front end runs [`ViewState::found_book_step`].
    InLibrary { library: LibraryId, book: BookId },
    /// The file is outside every library: the reader of the file shows.
    Outside {
        file: Box<OpenFile>,
        targets: Vec<AddTarget>,
        settings: ReaderSettings,
    },
    /// A reader shows the file already. If `close_copy` is `Some`, the reader that had the
    /// file went while the file opened: the front end releases that copy. Then it says the
    /// sentence for the other files.
    AlreadyOpen { close_copy: Option<FileId> },
}

impl OpenFileAnswer {
    /// Decides what the answer does. `shows_file` is true if a reader of the front end
    /// shows the file.
    pub fn step(self, shows_file: impl FnOnce(FileId) -> bool) -> FileOpened {
        match self.opening {
            Err(message) => FileOpened::Failed(message),
            Ok(FileOpening::InLibrary { library, book }) => FileOpened::InLibrary { library, book },
            Ok(FileOpening::Outside(file)) => FileOpened::Outside {
                file,
                targets: self.targets,
                settings: self.settings,
            },
            Ok(FileOpening::AlreadyOpen(file)) => FileOpened::AlreadyOpen {
                close_copy: (!shows_file(file)).then_some(file),
            },
        }
    }
}

/// What the front end runs when a library has the file that opens.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FoundBookStep {
    /// A reader shows the book already: the front end says the sentence, if any.
    Shown(Option<String>),
    /// In this order, the front end closes the reader that shows, selects the library of
    /// `select` if it is `Some`, runs [`ViewState::apply_found_book`], loads the detail of
    /// the book, and opens the reader with the toast `notice`.
    Open {
        select: Option<LibraryId>,
        notice: Option<String>,
    },
}

/// What the front end runs after the reader of a file attached to a book, and after it
/// showed the book in a new reader if the reader did not take it in place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AttachedFollowUp {
    /// The reader did not take the book in place: the front end releases the copy of the
    /// file.
    pub close_copy: bool,
    /// The book is in another library: the front end selects that library. Else it loads
    /// the libraries again. Then it runs [`ViewState::apply_attached`].
    pub select_library: bool,
}

/// What the front end runs after [`ViewState::apply_attached`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AttachedBook {
    /// The front end loads the detail of this book. Then it says the toast of
    /// [`ViewState::attached_notice`].
    pub load_detail: BookId,
}

/// A library has the file: what the front end does about the library.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundBook {
    /// True if the library is not the current library: the window selects it.
    pub other: bool,
    name: Option<String>,
}

impl FoundBook {
    /// The toast of the reader that opens: the library that the book came from, then
    /// `more`.
    pub fn notice(self, more: Option<String>) -> Option<String> {
        let other = self.other;
        let opened = self
            .name
            .filter(|_| other)
            .map(|name| source::opened_from(&name));
        match (opened, more) {
            (Some(opened), Some(more)) => Some(ryn_text::join_sentences([opened, more])),
            (opened, more) => opened.or(more),
        }
    }
}

/// What the attach of a reader to the book of its file needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttachRequest {
    pub library: LibraryId,
    pub book: BookId,
    /// True if the reader that shows is the page reader of a comic.
    pub comic: bool,
}

/// The book that the reader of a file attaches to.
#[derive(Debug, Clone, PartialEq)]
pub enum Attached {
    Book(ReaderBook),
    Comic(ComicBook),
}

/// What comes after the add of the file of a reader.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileAdded {
    /// The add failed for this reason.
    Failed(String),
    /// The file looks like a book of the library: the review of the add opens.
    Review,
    /// The file is this book: the reader attaches to it.
    Attach(BookId),
}

/// What comes after the review of the add of the file of a reader.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReviewDone {
    /// The add failed for this reason.
    Failed(String),
    /// The file is this book: the reader attaches to it.
    Attach(BookId),
    /// The add ends. The reader keeps the file.
    Stop,
}

/// The book of an add of one file: the book that it added, else the book that had it, else
/// the book that took it as another format.
fn book_of(report: &AddReport) -> Option<BookId> {
    report
        .added
        .first()
        .copied()
        .or_else(|| report.duplicates.first().map(|(_, book)| *book))
        .or_else(|| report.added_to.first().map(|(_, book)| *book))
}

/// Decides what comes after the add of the file of a reader.
pub fn file_added(report: &AddReport) -> FileAdded {
    if let Some((_, reason)) = report.failed.first() {
        FileAdded::Failed(reason.clone())
    } else if !report.review.is_empty() {
        FileAdded::Review
    } else if let Some(book) = book_of(report) {
        FileAdded::Attach(book)
    } else {
        FileAdded::Failed(no_pages().to_owned())
    }
}

/// Decides what comes after the review of the add of the file of a reader. `None` is a
/// review that the user cancelled.
pub fn review_done(report: Option<&AddReport>) -> ReviewDone {
    match report {
        Some(report) if !report.failed.is_empty() => ReviewDone::Failed(report.failed[0].1.clone()),
        Some(report) => match book_of(report) {
            Some(book) => ReviewDone::Attach(book),
            None => ReviewDone::Stop,
        },
        None => ReviewDone::Stop,
    }
}

pub fn add_failed_text(reason: &str) -> String {
    ryn_text::text!("opened-add-failed", reason = reason)
}

/// Takes the file URLs out of `urls`, and returns their paths. Every other URL stays.
pub fn take_file_urls(urls: &mut Vec<String>) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    urls.retain(|url| match ryn_api::file_url_path(url) {
        Some(path) => {
            paths.push(path);
            false
        }
        None => true,
    });
    paths
}

/// Takes the links of books out of `urls`. Every other URL stays.
pub fn take_book_links(urls: &mut Vec<String>) -> Vec<BookLink> {
    let mut links = Vec::new();
    urls.retain(|url| match BookLink::parse(url) {
        Some(link) => {
            links.push(link);
            false
        }
        None => true,
    });
    links
}

impl ViewState {
    /// The error if no file and no link opens now. A review of matching books waits for an
    /// answer in the sheet that an add from the reader needs too: it ends first.
    pub fn open_refused(&self) -> Option<String> {
        self.health
            .review
            .is_some()
            .then(|| finish_review().to_owned())
    }

    /// Decides what a double click on `paths` does. Returns `None` if there is no file. The
    /// first file opens, and the other files stay closed.
    pub fn open_file_start(&self, paths: &[PathBuf]) -> Option<OpenFileStart> {
        let path = paths.first()?.clone();
        if let Some(text) = self.open_refused() {
            return Some(OpenFileStart::Refused(text));
        }
        Some(OpenFileStart::Open {
            more: source::other_files(paths.len() - 1),
            request: OpenFileRequest {
                path,
                current: self.library.current.clone(),
                can_add: self.is_admin() && !self.unreachable(),
            },
        })
    }

    pub fn is_other_library(&self, library: &LibraryId) -> bool {
        self.library.current.as_ref() != Some(library)
    }

    /// `library` has the file that opens: the facts that the front end needs about it.
    pub fn found_book(&self, library: &LibraryId) -> FoundBook {
        FoundBook {
            other: self.is_other_library(library),
            name: self
                .library
                .libraries
                .iter()
                .find(|l| l.id == *library)
                .map(|l| l.name.clone()),
        }
    }

    /// A library has the file that opens. `more` is the sentence for the other files.
    /// `shown` is true if a reader of the front end shows the book already.
    pub fn found_book_step(
        &self,
        library: LibraryId,
        more: Option<String>,
        shown: bool,
    ) -> FoundBookStep {
        if shown {
            return FoundBookStep::Shown(more);
        }
        let found = self.found_book(&library);
        FoundBookStep::Open {
            select: found.other.then_some(library),
            notice: found.notice(more),
        }
    }

    /// A reader of a file opens over the window: the 3D library gives way to the library,
    /// so that the reader closes to the library. Returns true if the place changed.
    pub fn leave_3d_for_file(&mut self) -> bool {
        let leaves = self.screen == Screen::Library3d;
        if leaves {
            self.go(Screen::Library);
        }
        leaves
    }

    /// A library has the file that opens: the book screen of `book` shows under the reader.
    /// Before this, the front end selects the library if [`FoundBook::other`]. After this,
    /// it loads the detail of the book.
    pub fn apply_found_book(&mut self, book: BookId) {
        self.leave_3d_for_file();
        self.open_book(book);
    }

    /// True if the reader of a file that attached to a book reads privately: a device that
    /// cannot save keeps no place.
    pub fn attached_private(&self) -> bool {
        !self.can_save()
    }

    /// The reader of a file attached to a book of `library`. `in_place` is true if the
    /// reader took the book in place.
    pub fn attached_follow_up(&self, library: &LibraryId, in_place: bool) -> AttachedFollowUp {
        AttachedFollowUp {
            close_copy: !in_place,
            select_library: self.is_other_library(library),
        }
    }

    /// The reader of a file attached to `book`: the book screen of `book` shows under the
    /// reader.
    pub fn apply_attached(&mut self, book: BookId) -> AttachedBook {
        self.open_book(book);
        AttachedBook { load_detail: book }
    }

    /// The add of the file of a reader to `library` ended. If the add needs a review, the
    /// review of the file opens, or waits after the review that shows. Its choices go to
    /// `library`.
    pub fn apply_file_added(&mut self, library: LibraryId, report: &AddReport) -> FileAdded {
        let next = file_added(report);
        if next == FileAdded::Review {
            self.health.open_add_review(report, library, true);
        }
        next
    }

    /// The toast after the reader of a file attached to a book of `library`.
    pub fn attached_notice(&self, library: &LibraryId) -> String {
        let name = self
            .library
            .libraries
            .iter()
            .find(|l| l.id == *library)
            .map_or_else(String::new, |l| l.name.clone());
        ryn_text::text!("opened-added-to", name = name)
    }
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
