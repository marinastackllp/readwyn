use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::LibraryId;

/// The most entries of one book list, and the most files of one question about them: far more than
/// a real list has.
pub const MAX_BOOK_LIST_ENTRIES: usize = 10_000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookSource {
    pub id: String,
    pub name: String,
    pub host: String,
}

/// The SHA-256 of a file in 64 lowercase hexadecimal digits. No other text makes one, so it can
/// stand in an address and in a path.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct FileHash(String);

impl FileHash {
    pub fn new(text: &str) -> Option<FileHash> {
        let digit = |b: u8| b.is_ascii_digit() || (b'a'..=b'f').contains(&b);
        (text.len() == 64 && text.bytes().all(digit)).then(|| FileHash(text.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for FileHash {
    type Error = &'static str;

    fn try_from(text: String) -> Result<FileHash, &'static str> {
        // Not UI text: an error for developers.
        FileHash::new(&text).ok_or("a SHA-256 has 64 lowercase hexadecimal digits")
    }
}

impl From<FileHash> for String {
    fn from(hash: FileHash) -> String {
        hash.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceFile {
    pub sha256: FileHash,
    pub size: u64,
}

/// An entry of the file on the server. Add no field with an address: a hostile list could then send
/// the app to another host. Serde checks only the types: check an outside entry with
/// `ryn_book_sources::list`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookEntry {
    /// It stays the same if a corrected book replaces the entry.
    pub id: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subtitle: Option<String>,
    #[serde(default)]
    pub authors: Vec<String>,
    #[serde(default)]
    pub translators: Vec<String>,
    /// The year of the first publication of the work. A year before the common era is negative.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub year: Option<i32>,
    /// A BCP 47 tag, for example `en` or `en-GB`.
    pub language: String,
    /// Plain text. Each line is a paragraph.
    pub description: String,
    pub genres: Vec<String>,
    pub words: u64,
    /// The day of the publication in the book list, `YYYY-MM-DD`.
    pub added: String,
    pub epub: SourceFile,
    pub cover: SourceFile,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookList {
    pub source: String,
    pub entries: Vec<BookEntry>,
    pub state: BookListState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BookListState {
    Fresh,
    Kept(BookListFault),
    /// No kept list can be read. A source without a book is `Fresh`.
    Missing(BookListFault),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BookListFault {
    NoConnection,
    BadAnswer,
    NewerFormat,
}

/// The file at `path` passed each check, and the window can decode it as it is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookSourceCover {
    pub path: PathBuf,
    pub width: u32,
    pub height: u32,
}

/// The downloads that the user asked for, and the result of the last run until the window takes it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookQueue {
    pub state: BookQueueState,
    /// In the order of the downloads. A book leaves the queue when its library has it.
    pub books: Vec<QueuedBook>,
    /// Each library of this run, in the order of the first "Download".
    pub libraries: Vec<BookQueueLibrary>,
    /// The bytes of the books that arrived, and of the part of the present book.
    pub done: u64,
    /// The bytes of each book of this run without the failed ones.
    pub total: u64,
    /// For the whole queue. `None`: not known yet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seconds_left: Option<u64>,
}

impl BookQueue {
    pub fn added(&self) -> u32 {
        let added = self.libraries.iter().map(|library| library.added);
        added.fold(0, u32::saturating_add)
    }

    pub fn failed(&self) -> impl Iterator<Item = (&QueuedBook, BookQueueFault)> {
        self.books.iter().filter_map(|book| match book.state {
            QueuedBookState::Failed(fault) => Some((book, fault)),
            _ => None,
        })
    }

    /// The book that downloads or goes to its library, else the next one. In a stopped queue, it
    /// keeps its bytes. A stop by a fault is about the library of this book.
    pub fn present(&self) -> Option<&QueuedBook> {
        let of = |wanted: fn(&QueuedBookState) -> bool| {
            self.books.iter().find(move |book| wanted(&book.state))
        };
        of(|state| {
            matches!(
                state,
                QueuedBookState::Downloading { .. } | QueuedBookState::Adding
            )
        })
        .or_else(|| of(|state| *state == QueuedBookState::Waiting))
    }

    pub fn library(&self, id: &LibraryId) -> Option<&BookQueueLibrary> {
        self.libraries.iter().find(|library| library.id == *id)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookQueueLibrary {
    pub id: LibraryId,
    /// The name at the last "Download": a deleted library still needs one.
    pub name: String,
    /// The name of the computer that has the library. `None`: this computer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub computer: Option<String>,
    /// The books of this run that the library got. A run begins with a book for an idle queue, or
    /// with the first "Download" or "Try again" after [`BookQueueControl::EndShown`].
    pub added: u32,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BookQueueState {
    /// The queue is empty, and the window took the result of the last run.
    #[default]
    Idle,
    Running,
    Stopped(BookQueueStop),
    /// Each book arrived or failed. It stays, also over a new start of the app, until
    /// [`BookQueueControl::EndShown`] or [`BookQueueControl::DismissAll`].
    Ended {
        /// The window showed the result ([`BookQueueControl::EndShown`]), and a book failed.
        shown: bool,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BookQueueStop {
    User,
    /// The disk of this computer.
    DiskFull,
    /// The system refuses the folder of the downloads for another reason than a full disk.
    DiskError,
    /// The source does not answer, or the connection to it was lost.
    NoNetwork,
    /// The window shows another computer, or the computer of the library does not answer. The queue
    /// goes on by itself when that computer is in reach again.
    LibraryOutOfReach,
    /// The computer of the library is almost out of space.
    LibraryDiskFull,
    /// The user has no Admin access to the computer of the library any more.
    NotAllowed,
    /// The library was deleted.
    LibraryGone,
}

/// Why one book failed. The queue goes on with the next one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BookQueueFault {
    /// The size or the SHA-256 is not the one of the entry.
    DamagedFile,
    NotOnServer,
    LibraryRefused,
    LibraryGone,
    NotAllowed,
}

/// The queue keeps what it needs of the entry: the entry can change in the book list or leave it
/// before the download ends.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueuedBook {
    pub source: String,
    /// [`BookEntry::id`]
    pub entry: String,
    pub title: String,
    pub epub: SourceFile,
    pub library: LibraryId,
    pub state: QueuedBookState,
}

impl QueuedBook {
    pub fn key(&self) -> QueuedBookKey {
        QueuedBookKey {
            source: self.source.clone(),
            entry: self.entry.clone(),
            library: self.library.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct QueuedBookKey {
    pub source: String,
    pub entry: String,
    pub library: LibraryId,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum QueuedBookState {
    Waiting,
    Downloading { done: u64, total: u64 },
    Adding,
    Failed(BookQueueFault),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BookQueueControl {
    Stop,
    Continue,
    /// Puts a failed book at the end of the queue, and continues a stopped queue.
    TryAgain(QueuedBookKey),
    TryAgainAll,
    /// Takes one book out of the queue, with its partial file. A book that goes to its library now
    /// stays.
    Dismiss(QueuedBookKey),
    /// Empties the queue, deletes the partial files, and forgets the result. The books that arrived
    /// stay in their libraries.
    DismissAll,
    /// The window showed the result of a queue that [`BookQueueState::Ended`]. If no book failed,
    /// the queue is idle then. Else the failed books stay.
    EndShown,
    /// Only `ryn-app` sends it, once after its start: the saved queue goes on, unless the user
    /// stopped it. `readwyn-cli` must not start a download.
    AppStarted,
}

#[cfg(test)]
#[path = "book_sources_tests.rs"]
mod tests;
