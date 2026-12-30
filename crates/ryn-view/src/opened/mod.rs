pub mod actions;
pub mod place;

use std::path::PathBuf;

use ryn_api::{
    AddReport, BookId, BookLink, ComicBook, FileContent, FileId, FileOpening, LibraryId, OpenFile,
    ReaderBook, ReaderSettings, ReadingPosition,
};

use self::place::PlaceOfAdd;
use crate::reader::open::ReaderOpens;
use crate::reader::source::{self, AddTarget};
use crate::state::{Screen, ViewState};

fn finish_review() -> &'static str {
    ryn_text::text!("opened-finish-review")
}
fn review_gone() -> &'static str {
    ryn_text::text!("opened-review-gone")
}
fn no_pages() -> &'static str {
    ryn_text::text!("opened-no-pages")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenFileRequest {
    pub path: PathBuf,
    pub current: Option<LibraryId>,
    pub can_add: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpenFileStart {
    Refused(String),
    Open {
        request: OpenFileRequest,
        more: Option<String>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct OpenFileAnswer {
    pub opening: Result<FileOpening, String>,
    pub targets: Vec<AddTarget>,
    pub settings: ReaderSettings,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RunningAdd {
    pub file: OpenFile,
    pub targets: Vec<AddTarget>,
    pub place: PlaceOfAdd,
}

impl RunningAdd {
    fn file_to_show_again(&self) -> OpenFile {
        let mut file = self.file.clone();
        if let Some(left) = self.place.left() {
            file.content = left;
        }
        file
    }

    pub fn failed_text(&self, reason: &str) -> String {
        let title = match &self.file.content {
            FileContent::Book(book) => &book.title,
            FileContent::Comic(comic) => &comic.title,
        };
        ryn_text::text!(
            "opened-file-add-failed",
            title = title.as_str(),
            reason = reason
        )
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum FileOpened {
    Failed(String),
    InLibrary {
        library: LibraryId,
        book: BookId,
    },
    Outside {
        file: Box<OpenFile>,
        targets: Vec<AddTarget>,
        settings: ReaderSettings,
        adding: bool,
    },
    AlreadyOpen {
        close_copy: Option<FileId>,
    },
    Late {
        close_copy: Option<FileId>,
    },
}

impl OpenFileAnswer {
    pub fn step(self, seq: u64, opens: &mut ReaderOpens, shown: bool) -> FileOpened {
        let unshown = match self.opening {
            Ok(FileOpening::AlreadyOpen(file)) if !shown => Some(file),
            _ => None,
        };
        if unshown.is_some() && opens.leaves_file_to_another_call(seq) {
            return FileOpened::AlreadyOpen { close_copy: None };
        }
        let late = !opens.answer(seq);
        match self.opening {
            Err(message) => FileOpened::Failed(message),
            Ok(FileOpening::InLibrary { .. }) if late => FileOpened::Late { close_copy: None },
            Ok(FileOpening::Outside(file)) if late => FileOpened::Late {
                close_copy: Some(file.id),
            },
            Ok(FileOpening::InLibrary { library, book }) => FileOpened::InLibrary { library, book },
            Ok(FileOpening::Outside(file)) => FileOpened::Outside {
                file,
                targets: self.targets,
                settings: self.settings,
                adding: false,
            },
            Ok(FileOpening::AlreadyOpen(file)) => match opens.running_add(file) {
                Some(add) if unshown.is_some() && !late => FileOpened::Outside {
                    file: Box::new(add.file_to_show_again()),
                    targets: add.targets.clone(),
                    settings: self.settings,
                    adding: true,
                },
                Some(_) => FileOpened::AlreadyOpen { close_copy: None },
                None => FileOpened::AlreadyOpen {
                    close_copy: unshown,
                },
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FoundBookStep {
    Shown(Option<String>),
    Open {
        select: Option<LibraryId>,
        notice: Option<String>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AttachedFollowUp {
    pub close_copy: bool,
    pub select_library: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AttachedBook {
    pub load_detail: BookId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundBook {
    pub other: bool,
    name: Option<String>,
}

impl FoundBook {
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttachRequest {
    pub library: LibraryId,
    pub book: BookId,
    pub comic: bool,
    pub place: PlaceOfAdd,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AttachAnswer {
    pub opened: Attached,
    /// A book read to its end opens without a place, so `opened` does not show this progress.
    pub has_progress: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Attached {
    Book(ReaderBook),
    Comic(ComicBook),
}

impl From<FileContent> for Attached {
    fn from(content: FileContent) -> Self {
        match content {
            FileContent::Book(book) => Attached::Book(book),
            FileContent::Comic(comic) => Attached::Comic(comic),
        }
    }
}

impl Attached {
    fn content(&self) -> FileContent {
        match self {
            Attached::Book(book) => FileContent::Book(book.clone()),
            Attached::Comic(comic) => FileContent::Comic(comic.clone()),
        }
    }

    fn position_mut(&mut self) -> &mut Option<ReadingPosition> {
        match self {
            Attached::Book(book) => &mut book.position,
            Attached::Comic(comic) => &mut comic.position,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileAdded {
    Failed(String),
    Review,
    Attach(BookId),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReviewDone {
    Failed(String),
    Attach(BookId),
    Stop,
}

fn book_of(report: &AddReport) -> Option<BookId> {
    report
        .added
        .first()
        .copied()
        .or_else(|| report.duplicates.first().map(|(_, book)| *book))
        .or_else(|| report.added_to.first().map(|(_, book)| *book))
}

pub fn file_added(report: &AddReport) -> FileAdded {
    if let Some((_, error)) = report.failed.first() {
        FileAdded::Failed(error.message.clone())
    } else if !report.review.is_empty() {
        FileAdded::Review
    } else if let Some(book) = book_of(report) {
        FileAdded::Attach(book)
    } else {
        FileAdded::Failed(no_pages().to_owned())
    }
}

pub fn review_done(report: Option<&AddReport>) -> ReviewDone {
    match report {
        Some(report) if !report.failed.is_empty() => {
            ReviewDone::Failed(report.failed[0].1.message.clone())
        }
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
    /// A review of matching books uses the sheet that an add from the reader needs too: it ends
    /// first.
    pub fn open_refused(&self) -> Option<String> {
        self.health
            .review
            .is_some()
            .then(|| finish_review().to_owned())
    }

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

    pub fn leave_3d_for_file(&mut self) -> bool {
        let leaves = self.screen == Screen::Library3d;
        if leaves {
            self.go(Screen::Library);
        }
        leaves
    }

    pub fn apply_found_book(&mut self, book: BookId) {
        self.leave_3d_for_file();
        self.open_book(book);
    }

    pub fn attached_private(&self) -> bool {
        !self.can_save()
    }

    pub fn attached_follow_up(&self, library: &LibraryId, in_place: bool) -> AttachedFollowUp {
        AttachedFollowUp {
            close_copy: !in_place,
            select_library: self.is_other_library(library),
        }
    }

    pub fn apply_attached(&mut self, book: BookId) -> AttachedBook {
        self.open_book(book);
        AttachedBook { load_detail: book }
    }

    pub fn apply_file_added(
        &mut self,
        library: LibraryId,
        report: &AddReport,
        shown: bool,
    ) -> FileAdded {
        let next = file_added(report);
        if next == FileAdded::Review {
            if !shown {
                return FileAdded::Failed(review_gone().to_owned());
            }
            self.health.open_add_review(report, library, true);
        }
        next
    }

    pub fn added_not_open(&self, library: &LibraryId, reason: &str) -> String {
        let name = self.name_of_library(library).unwrap_or_default();
        ryn_text::text!(
            "opened-added-not-open",
            name = name.as_str(),
            reason = reason
        )
    }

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
