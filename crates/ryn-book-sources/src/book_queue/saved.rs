//! What the file of the queue keeps. Each change is one line of the file, and the same
//! [`Saved::apply`] makes the state at the change and at the next start.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use ryn_api::{
    BookQueue, BookQueueFault, BookQueueLibrary, BookQueueState, BookQueueStop, LibraryId,
    QueuedBook, QueuedBookKey, QueuedBookState, SourceFile,
};
use ryn_parse::clean::clean_value;
use serde::{Deserialize, Serialize};

use crate::book_queue::libraries::{LibraryComputer, LibraryPlace, MAX_NAME_OR_ID_BYTES};
use crate::list;

/// The place of a book in the order of the downloads.
pub(crate) type Serial = u64;

/// Far more than one person has. Each change looks through them.
pub(crate) const MAX_LIBRARIES: usize = 256;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "Plain", into = "Plain")]
pub(crate) struct Saved {
    state: BookQueueState,
    books: BTreeMap<Serial, SavedBook>,
    libraries: Vec<SavedLibrary>,
    /// The bytes of the books of this run that arrived.
    arrived: u64,
    // The indexes of `books`: a queue of thousands of books must not look through all of them at
    // each change.
    unfinished: BTreeSet<Serial>,
    keys: HashMap<QueuedBookKey, Serial>,
}

#[derive(Serialize, Deserialize)]
struct Plain {
    state: BookQueueState,
    books: BTreeMap<Serial, SavedBook>,
    libraries: Vec<SavedLibrary>,
    arrived: u64,
}

impl From<Plain> for Saved {
    fn from(plain: Plain) -> Saved {
        let mut saved = Saved {
            state: plain.state,
            libraries: plain.libraries,
            arrived: plain.arrived,
            ..Saved::default()
        };
        for (serial, book) in plain.books {
            saved.insert(serial, book);
        }
        // Only a file from outside has another state here.
        if !matches!(
            saved.state,
            BookQueueState::Running | BookQueueState::Stopped(_)
        ) && !saved.unfinished.is_empty()
        {
            saved.state = BookQueueState::Running;
        }
        saved.end_if_done();
        saved
    }
}

impl From<Saved> for Plain {
    fn from(saved: Saved) -> Plain {
        Plain {
            state: saved.state,
            books: saved.books,
            libraries: saved.libraries,
            arrived: saved.arrived,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct SavedBook {
    pub(crate) source: String,
    pub(crate) entry: String,
    pub(crate) title: String,
    pub(crate) epub: SourceFile,
    pub(crate) library: LibraryId,
    pub(crate) state: SavedBookState,
}

impl SavedBook {
    pub(crate) fn key(&self) -> QueuedBookKey {
        QueuedBookKey {
            source: self.source.clone(),
            entry: self.entry.clone(),
            library: self.library.clone(),
        }
    }

    /// Another title is no other book.
    pub(crate) fn is_same_download(&self, other: &SavedBook) -> bool {
        self.epub == other.epub
            && self.library == other.library
            && self.entry == other.entry
            && self.source == other.source
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum SavedBookState {
    Waiting,
    Failed(BookQueueFault),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct SavedLibrary {
    pub(crate) place: LibraryPlace,
    pub(crate) added: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Change {
    Whole(Saved),
    Asked {
        place: LibraryPlace,
        books: Vec<SavedBook>,
    },
    Added(Serial),
    Failed {
        books: Vec<Serial>,
        fault: BookQueueFault,
    },
    Again(Vec<Serial>),
    TakenOut(Serial),
    Stopped(BookQueueStop),
    Continued,
    EndShown,
}

impl Change {
    /// The file is data from outside when it is read back.
    pub(crate) fn is_valid(&self) -> bool {
        match self {
            Change::Whole(saved) => {
                saved.books.values().all(valid_book)
                    && saved.libraries.len() <= MAX_LIBRARIES
                    && saved.libraries.iter().all(|l| valid_place(&l.place))
                    && saved
                        .books
                        .values()
                        .all(|book| saved.library(&book.library).is_some())
            }
            Change::Asked { place, books } => {
                valid_place(place)
                    && books
                        .iter()
                        .all(|book| valid_book(book) && book.library == place.id)
            }
            _ => true,
        }
    }

    pub(crate) fn has_numbers(&self) -> bool {
        matches!(
            self,
            Change::Added(_) | Change::Failed { .. } | Change::Again(_) | Change::TakenOut(_)
        )
    }
}

fn valid_book(book: &SavedBook) -> bool {
    // The app can lose a source: the download then fails, and the other books go on.
    list::is_id(&book.source)
        && list::is_id(&book.entry)
        && list::is_title(&book.title)
        && list::is_epub(&book.epub)
}

fn valid_place(place: &LibraryPlace) -> bool {
    let valid = |text: &str| {
        text.len() <= MAX_NAME_OR_ID_BYTES && clean_value(text).as_deref() == Some(text)
    };
    let computer = |c: &LibraryComputer| valid(&c.id) && valid(&c.name);
    valid(&place.id.0) && valid(&place.name) && place.computer.as_ref().is_none_or(computer)
}

impl Saved {
    pub(crate) fn state(&self) -> BookQueueState {
        self.state
    }

    pub(crate) fn next(&self) -> Option<(Serial, &SavedBook)> {
        let serial = *self.unfinished.first()?;
        Some((serial, self.books.get(&serial)?))
    }

    pub(crate) fn book(&self, serial: Serial) -> Option<&SavedBook> {
        self.books.get(&serial)
    }

    pub(crate) fn serial(&self, key: &QueuedBookKey) -> Option<Serial> {
        self.keys.get(key).copied()
    }

    pub(crate) fn place(&self, library: &LibraryId) -> Option<&LibraryPlace> {
        self.library(library).map(|library| &library.place)
    }

    fn library(&self, id: &LibraryId) -> Option<&SavedLibrary> {
        self.libraries
            .iter()
            .find(|library| library.place.id == *id)
    }

    pub(crate) fn takes_library(&self, id: &LibraryId) -> bool {
        self.libraries.len() < MAX_LIBRARIES || self.library(id).is_some()
    }

    pub(crate) fn unfinished(&self) -> impl Iterator<Item = (Serial, &SavedBook)> {
        self.unfinished
            .iter()
            .filter_map(|serial| Some((*serial, self.books.get(serial)?)))
    }

    pub(crate) fn failed(&self) -> Vec<Serial> {
        let failed = |book: &SavedBook| matches!(book.state, SavedBookState::Failed(_));
        self.books
            .iter()
            .filter(|(_, book)| failed(book))
            .map(|(serial, _)| *serial)
            .collect()
    }

    pub(crate) fn files(&self) -> impl Iterator<Item = &SourceFile> {
        self.books.values().map(|book| &book.epub)
    }

    fn insert(&mut self, serial: Serial, book: SavedBook) {
        // A file from outside can hold one book twice.
        if self.keys.contains_key(&book.key()) {
            return;
        }
        self.keys.insert(book.key(), serial);
        if !matches!(book.state, SavedBookState::Failed(_)) {
            self.unfinished.insert(serial);
        }
        self.books.insert(serial, book);
    }

    fn remove(&mut self, serial: Serial) -> Option<SavedBook> {
        let book = self.books.remove(&serial)?;
        self.keys.remove(&book.key());
        self.unfinished.remove(&serial);
        Some(book)
    }

    fn push(&mut self, book: SavedBook) {
        let last = self.books.last_key_value().map_or(0, |(serial, _)| *serial);
        // Only a damaged file has the last number: the book does not replace another one.
        if let Some(serial) = last.checked_add(1) {
            self.insert(serial, book);
        }
    }

    fn fail(&mut self, serial: Serial, fault: BookQueueFault) {
        if let Some(book) = self.books.get_mut(&serial) {
            book.state = SavedBookState::Failed(fault);
            self.unfinished.remove(&serial);
        }
    }

    pub(crate) fn apply(&mut self, change: Change) {
        match change {
            Change::Whole(saved) => *self = saved,
            Change::Asked { place, books } => {
                self.start_run();
                match self.libraries.iter_mut().find(|l| l.place.id == place.id) {
                    Some(library) => library.place = place,
                    None => self.libraries.push(SavedLibrary { place, added: 0 }),
                }
                for book in books {
                    self.ask(book);
                }
                self.state = BookQueueState::Running;
                self.end_if_done();
            }
            Change::Added(serial) => {
                if let Some(book) = self.remove(serial) {
                    self.arrived = self.arrived.saturating_add(book.epub.size);
                    let library = self
                        .libraries
                        .iter_mut()
                        .find(|library| library.place.id == book.library);
                    if let Some(library) = library {
                        library.added = library.added.saturating_add(1);
                    }
                }
                self.end_if_done();
            }
            Change::Failed { books, fault } => {
                for serial in books {
                    self.fail(serial, fault);
                }
                self.end_if_done();
            }
            Change::Again(books) => {
                self.start_run();
                for serial in books {
                    if let Some(book) = self.remove(serial) {
                        self.push(SavedBook {
                            state: SavedBookState::Waiting,
                            ..book
                        });
                    }
                }
                self.state = BookQueueState::Running;
                self.end_if_done();
            }
            Change::TakenOut(serial) => {
                let library = |saved: &Saved| saved.next().map(|(_, book)| book.library.clone());
                let stopped_at = library(self);
                self.remove(serial);
                // The next library has no fault.
                if self.stop_is_about_a_library() && library(self) != stopped_at {
                    self.state = BookQueueState::Running;
                }
                self.end_if_done();
            }
            Change::Stopped(reason) => {
                self.state = BookQueueState::Stopped(reason);
                self.end_if_done();
            }
            Change::Continued => {
                self.state = BookQueueState::Running;
                self.end_if_done();
            }
            Change::EndShown => {
                if matches!(self.state, BookQueueState::Ended { .. }) {
                    self.state = BookQueueState::Ended { shown: true };
                    self.end_if_done();
                }
            }
        }
    }

    fn ask(&mut self, book: SavedBook) {
        match self.serial(&book.key()) {
            // A corrected book replaces the old one in the list, and the server can lose the old
            // file.
            Some(serial) if self.unfinished.contains(&serial) => {
                self.books.insert(serial, book);
            }
            Some(serial) => {
                self.remove(serial);
                self.push(book);
            }
            None => self.push(book),
        }
    }

    fn stop_is_about_a_library(&self) -> bool {
        match self.state {
            BookQueueState::Stopped(reason) => match reason {
                BookQueueStop::LibraryOutOfReach
                | BookQueueStop::LibraryDiskFull
                | BookQueueStop::NotAllowed
                | BookQueueStop::LibraryGone => true,
                BookQueueStop::User
                | BookQueueStop::DiskFull
                | BookQueueStop::DiskError
                | BookQueueStop::NoNetwork => false,
            },
            _ => false,
        }
    }

    fn start_run(&mut self) {
        if self.state == (BookQueueState::Ended { shown: true }) {
            self.arrived = 0;
            for library in &mut self.libraries {
                library.added = 0;
            }
        }
    }

    fn end_if_done(&mut self) {
        if !self.unfinished.is_empty() {
            return;
        }
        let shown = self.state == (BookQueueState::Ended { shown: true });
        let added = self.libraries.iter().any(|library| library.added > 0);
        if self.books.is_empty() && (shown || !added) {
            *self = Saved::default();
        } else {
            self.state = BookQueueState::Ended { shown };
        }
    }

    pub(crate) fn shown(&self, present: Option<(Serial, QueuedBookState)>) -> BookQueue {
        let mut total = self.arrived;
        let mut used: HashSet<&LibraryId> = HashSet::new();
        let books = self.books.iter().map(|(serial, book)| {
            used.insert(&book.library);
            let state = match (book.state, present) {
                (SavedBookState::Failed(fault), _) => QueuedBookState::Failed(fault),
                (_, Some((held, state))) if held == *serial => state,
                _ => QueuedBookState::Waiting,
            };
            if !matches!(state, QueuedBookState::Failed(_)) {
                total = total.saturating_add(book.epub.size);
            }
            QueuedBook {
                source: book.source.clone(),
                entry: book.entry.clone(),
                title: book.title.clone(),
                epub: book.epub.clone(),
                library: book.library.clone(),
                state,
            }
        });
        let books = books.collect();
        let libraries = self
            .libraries
            .iter()
            .filter(|library| library.added > 0 || used.contains(&library.place.id))
            .map(|library| BookQueueLibrary {
                id: library.place.id.clone(),
                name: library.place.name.clone(),
                computer: library.place.computer.as_ref().map(|c| c.name.clone()),
                added: library.added,
            })
            .collect();
        let part = match present {
            Some((_, QueuedBookState::Downloading { done, .. })) => done,
            Some((serial, QueuedBookState::Adding)) => {
                self.books.get(&serial).map_or(0, |book| book.epub.size)
            }
            _ => 0,
        };
        BookQueue {
            state: self.state,
            books,
            libraries,
            done: self.arrived.saturating_add(part).min(total),
            total,
            seconds_left: None,
        }
    }
}

#[cfg(test)]
#[path = "saved_tests.rs"]
pub(crate) mod tests;
