use std::collections::{HashMap, HashSet};

use ryn_api::server::download_size_label;
use ryn_api::{
    BookEntry, BookId, BookQueueControl, BookQueueFault, BookQueueState, BookQueueStop, QueuedBook,
    QueuedBookKey, QueuedBookState,
};
use ryn_text::text;

use super::actions::QueueRequest;
use super::queue::{bytes_line, fault_text, share, stop_words};
use crate::book::join_and;
use crate::format::{grouped, language_name};
use crate::state::ViewState;

/// A book of the list, for the library of the window.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum EntryState {
    #[default]
    Rest,
    Owned(BookId),
    Waiting,
    /// It downloads or goes to its library. In a stopped queue it waits with its part.
    Present {
        share: f32,
    },
    Failed(BookQueueFault),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryAction {
    Download,
    Read(BookId),
    TryAgain,
    /// "Don't download"
    Skip,
}

impl EntryAction {
    pub fn label(self) -> &'static str {
        match self {
            EntryAction::Download => text!("book-sources-download"),
            EntryAction::Read(_) => text!("book-sources-read"),
            EntryAction::TryAgain => text!("book-sources-try-again"),
            EntryAction::Skip => text!("book-sources-skip"),
        }
    }

    pub fn spoken(self, title: &str) -> String {
        match self {
            EntryAction::Download => text!("book-sources-download-spoken", title = title),
            EntryAction::Read(_) => text!("book-sources-read-spoken", title = title),
            EntryAction::TryAgain => text!("book-sources-try-again-spoken", title = title),
            EntryAction::Skip => text!("book-sources-skip-spoken", title = title),
        }
    }
}

impl EntryState {
    /// `None` for the present book: "Stop" is about the whole queue.
    pub fn action(self) -> Option<EntryAction> {
        match self {
            EntryState::Rest => Some(EntryAction::Download),
            EntryState::Owned(book) => Some(EntryAction::Read(book)),
            EntryState::Waiting => Some(EntryAction::Skip),
            EntryState::Present { .. } => None,
            EntryState::Failed(_) => Some(EntryAction::TryAgain),
        }
    }

    pub(super) fn can_download(self) -> bool {
        matches!(self, EntryState::Rest | EntryState::Failed(_))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryMenuItem {
    Open,
    Act(EntryAction),
    Stop,
    Continue,
    Select,
    Deselect,
}

impl EntryMenuItem {
    pub fn label(self) -> &'static str {
        match self {
            EntryMenuItem::Open => text!("book-sources-open"),
            EntryMenuItem::Act(action) => action.label(),
            EntryMenuItem::Stop => text!("book-sources-stop"),
            EntryMenuItem::Continue => text!("book-sources-continue"),
            EntryMenuItem::Select => text!("book-sources-select"),
            EntryMenuItem::Deselect => text!("book-sources-deselect"),
        }
    }

    pub fn spoken(self) -> Option<&'static str> {
        match self {
            EntryMenuItem::Stop => Some(text!("book-sources-stop-spoken")),
            EntryMenuItem::Continue => Some(text!("book-sources-continue-spoken")),
            _ => None,
        }
    }
}

/// The large button on the page of a book.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageButton {
    Act(EntryAction),
    Stop,
    Continue,
    CancelDownload,
}

impl PageButton {
    pub fn is_primary(self) -> bool {
        match self {
            PageButton::Act(action) => action != EntryAction::Skip,
            PageButton::Continue => true,
            PageButton::Stop | PageButton::CancelDownload => false,
        }
    }

    pub fn label(self, entry: &BookEntry) -> String {
        match self {
            PageButton::Act(EntryAction::Download) => text!(
                "book-sources-download-size",
                size = download_size_label(entry.epub.size)
            ),
            PageButton::Act(action) => action.label().to_owned(),
            PageButton::Stop => text!("book-sources-stop").to_owned(),
            PageButton::Continue => text!("book-sources-continue").to_owned(),
            PageButton::CancelDownload => text!("book-sources-cancel").to_owned(),
        }
    }

    pub fn spoken(self, entry: &BookEntry) -> String {
        let title = entry.title.as_str();
        match self {
            PageButton::Act(EntryAction::Download) => text!(
                "book-sources-download-size-spoken",
                title = title,
                size = download_size_label(entry.epub.size)
            ),
            PageButton::Act(action) => action.spoken(title),
            PageButton::Stop => text!("book-sources-stop-spoken").to_owned(),
            PageButton::Continue => text!("book-sources-continue-spoken").to_owned(),
            PageButton::CancelDownload => text!("book-sources-cancel").to_owned(),
        }
    }
}

/// What the page of a book shows around its button.
#[derive(Debug, Clone, PartialEq)]
pub struct BookPage {
    pub button: PageButton,
    /// "Don't download", beside "Continue".
    pub second: Option<PageButton>,
    pub words: Option<String>,
    /// The words are the description of the button, but not if they change all the time.
    pub described: bool,
    pub is_fault: bool,
    pub share: Option<f32>,
}

impl BookPage {
    fn of(button: PageButton) -> BookPage {
        BookPage {
            button,
            second: None,
            words: None,
            described: true,
            is_fault: false,
            share: None,
        }
    }
}

/// "1874 · 96,400 words · English"
pub fn entry_facts(entry: &BookEntry) -> String {
    let year = entry.year.map(|year| {
        if year < 0 {
            text!(
                "book-sources-year-bc",
                year = year.unsigned_abs().to_string()
            )
        } else {
            year.to_string()
        }
    });
    let words = (entry.words > 0).then(|| {
        text!(
            "book-sources-words",
            shown = grouped(entry.words),
            count = entry.words
        )
    });
    let language = (!entry.language.is_empty()).then(|| language_name(&entry.language).to_owned());
    [year, words, language]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" · ")
}

pub fn entry_authors(entry: &BookEntry) -> String {
    join_and(&entry.authors)
}

pub fn entry_translators(entry: &BookEntry) -> Option<String> {
    (!entry.translators.is_empty()).then(|| {
        text!(
            "book-sources-translators",
            names = join_and(&entry.translators)
        )
    })
}

fn queued_state(book: &QueuedBook) -> EntryState {
    match book.state {
        QueuedBookState::Waiting => EntryState::Waiting,
        QueuedBookState::Downloading { done, total } => EntryState::Present {
            share: share(done, total),
        },
        QueuedBookState::Adding => EntryState::Present { share: 1.0 },
        QueuedBookState::Failed(fault) => EntryState::Failed(fault),
    }
}

impl ViewState {
    pub fn entry_state(&self, id: &str) -> EntryState {
        let sources = &self.book_sources;
        sources.states.get(id).copied().unwrap_or_default()
    }

    /// The books of the queue that are for the library of the window.
    fn queued_here(&self) -> impl Iterator<Item = &QueuedBook> {
        let source = self.book_sources.source.as_ref().map(|source| &source.id);
        let library = self.window_library();
        self.book_sources
            .queue
            .books
            .iter()
            .filter(move |book| Some(&book.source) == source && Some(&book.library) == library)
    }

    /// After each change of the list, of the queue, or of the files that the library has.
    pub(crate) fn follow_source_states(&mut self) {
        let mut states: HashMap<String, EntryState> = HashMap::new();
        for (id, fault) in &self.book_sources.marks {
            states.insert(id.clone(), EntryState::Failed(*fault));
        }
        for id in &self.book_sources.arriving {
            states.insert(id.clone(), EntryState::Present { share: 1.0 });
        }
        let queued: Vec<(&String, EntryState)> = self
            .queued_here()
            .map(|book| (&book.entry, queued_state(book)))
            .collect();
        for (id, state) in &queued {
            states.insert((*id).clone(), *state);
        }
        let busy: HashSet<&String> = queued
            .iter()
            .filter(|(_, state)| !state.can_download())
            .map(|(id, _)| *id)
            .collect();
        let sources = &self.book_sources;
        for entry in sources.entries().iter().chain(sources.open.as_ref()) {
            if let Some(book) = sources.owned_book(entry)
                && !busy.contains(&entry.id)
            {
                states.insert(entry.id.clone(), EntryState::Owned(book));
            }
        }
        self.book_sources.states = states;
    }

    /// The description of a tile. It has no percent.
    pub fn entry_described(&self, id: &str) -> Option<String> {
        match self.entry_state(id) {
            EntryState::Rest => None,
            EntryState::Owned(_) => Some(text!(
                "book-sources-owned-state",
                library = self.window_library_name()
            )),
            EntryState::Present { .. } if self.queue_runs() => {
                Some(text!("book-sources-downloading-state").to_owned())
            }
            EntryState::Waiting | EntryState::Present { .. } => {
                Some(text!("book-sources-waits-state").to_owned())
            }
            EntryState::Failed(_) => Some(text!("book-sources-failed-state").to_owned()),
        }
    }

    /// All that a screen reader says after the name of a tile, as for a book of the library.
    /// `place` is the place of the book and the number of the books that show.
    pub fn entry_item_description(
        &self,
        id: &str,
        selected: bool,
        place: (usize, usize),
    ) -> String {
        let parts = [
            selected.then(|| text!("library-book-selected").to_owned()),
            self.entry_described(id),
            Some(text!(
                "library-book-place",
                index = place.0,
                count = place.1
            )),
            Some(text!("library-book-opens-page").to_owned()),
        ];
        crate::library::join_facts(parts.into_iter().flatten().collect())
    }

    pub fn in_library_words(&self) -> String {
        text!(
            "book-sources-in-library",
            library = self.window_library_name()
        )
    }

    pub fn entry_menu(&self, id: &str) -> Vec<EntryMenuItem> {
        let action = match self.entry_state(id).action() {
            Some(action) => EntryMenuItem::Act(action),
            None if self.queue_runs() => EntryMenuItem::Stop,
            None => EntryMenuItem::Continue,
        };
        let select = if self.book_sources.selection.contains(id.to_owned()) {
            EntryMenuItem::Deselect
        } else {
            EntryMenuItem::Select
        };
        vec![EntryMenuItem::Open, action, select]
    }

    pub fn source_book_page(&self, entry: &BookEntry) -> BookPage {
        let queue = &self.book_sources.queue;
        let stop = match queue.state {
            BookQueueState::Stopped(stop) => Some(stop),
            _ => None,
        };
        let state = self.entry_state(&entry.id);
        match (state, stop) {
            (EntryState::Rest, _) => BookPage::of(PageButton::Act(EntryAction::Download)),
            (EntryState::Owned(book), _) => BookPage::of(PageButton::Act(EntryAction::Read(book))),
            (EntryState::Failed(fault), _) => {
                let library = self
                    .window_library()
                    .and_then(|library| queue.library(library));
                BookPage {
                    words: Some(fault_text(
                        fault,
                        None,
                        self.window_library_name(),
                        library.and_then(|library| library.computer.as_deref()),
                    )),
                    is_fault: true,
                    ..BookPage::of(PageButton::Act(EntryAction::TryAgain))
                }
            }
            (EntryState::Waiting | EntryState::Present { .. }, Some(stop)) => BookPage {
                second: (state == EntryState::Waiting && stop != BookQueueStop::LibraryGone)
                    .then_some(PageButton::Act(EntryAction::Skip)),
                words: stop_words(queue, stop),
                is_fault: stop != BookQueueStop::User,
                ..BookPage::of(match stop {
                    BookQueueStop::LibraryGone => PageButton::CancelDownload,
                    _ => PageButton::Continue,
                })
            },
            (EntryState::Waiting, None) => {
                let before = queue
                    .books
                    .iter()
                    .take_while(|book| {
                        book.entry != entry.id || Some(&book.library) != self.window_library()
                    })
                    .filter(|book| !matches!(book.state, QueuedBookState::Failed(_)))
                    .count();
                BookPage {
                    words: (before > 0).then(|| {
                        text!(
                            "book-sources-waits-for",
                            shown = grouped(before as u64),
                            count = before
                        )
                    }),
                    ..BookPage::of(PageButton::Act(EntryAction::Skip))
                }
            }
            (EntryState::Present { share }, None) => BookPage {
                words: Some(bytes_line(
                    (f64::from(share) * entry.epub.size as f64) as u64,
                    entry.epub.size,
                )),
                described: false,
                share: Some(share),
                ..BookPage::of(PageButton::Stop)
            },
        }
    }

    pub fn start_request(&mut self, books: Vec<BookEntry>) -> Option<QueueRequest> {
        let library = self.library.current.clone()?;
        let source = self.book_sources.source_id()?;
        if books.is_empty() {
            return None;
        }
        for book in &books {
            self.book_sources.marks.remove(&book.id);
        }
        Some(QueueRequest::Start {
            source,
            books,
            library,
        })
    }

    /// `None` for "Read", and for a book that is not there any more.
    pub fn entry_request(&mut self, id: &str, action: EntryAction) -> Option<QueueRequest> {
        let entry = self.book_sources.entry(id)?.clone();
        let queued = self.queued_here().find(|book| book.entry == id);
        let key: Option<QueuedBookKey> = queued.map(QueuedBook::key);
        match (action, key) {
            (EntryAction::Read(_), _) | (EntryAction::Skip, None) => None,
            (EntryAction::Skip, Some(key)) => {
                Some(QueueRequest::Control(BookQueueControl::Dismiss(key)))
            }
            (EntryAction::TryAgain, Some(key)) => {
                Some(QueueRequest::Control(BookQueueControl::TryAgain(key)))
            }
            (EntryAction::Download | EntryAction::TryAgain, _) => self.start_request(vec![entry]),
        }
    }
}

#[cfg(test)]
#[path = "book_tests.rs"]
mod tests;
