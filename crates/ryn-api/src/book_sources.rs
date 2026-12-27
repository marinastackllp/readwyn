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

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookQueue {
    pub state: BookQueueState,
    /// In the order of the downloads. A book leaves the queue when its library has it.
    pub books: Vec<QueuedBook>,
    /// The books that reached their library. It starts again from 0 when a book enters an empty
    /// queue, and after `DismissAll`.
    pub added: u32,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BookQueueState {
    /// Also the state of an empty queue.
    #[default]
    Running,
    Stopped(BookQueueStop),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BookQueueStop {
    User,
    DiskFull,
    NoNetwork,
    LibraryOutOfReach,
}

/// The queue keeps the whole entry: the entry can change in the book list or leave it before the
/// download ends.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueuedBook {
    pub source: String,
    pub library: LibraryId,
    pub entry: BookEntry,
    pub state: QueuedBookState,
}

impl QueuedBook {
    pub fn key(&self) -> QueuedBookKey {
        QueuedBookKey {
            source: self.source.clone(),
            entry: self.entry.id.clone(),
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum QueuedBookState {
    Waiting,
    Downloading { done: u64, total: u64 },
    Adding,
    Failed { message: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BookQueueControl {
    Stop,
    Continue,
    TryAgain(QueuedBookKey),
    /// Takes a waiting or failed book out of the queue, with its partial file.
    Dismiss(QueuedBookKey),
    DismissAll,
    /// Only the app calls it, once after its start: the saved queue goes on, unless the user
    /// stopped it. `readwyn-cli` must not start a download.
    AppStarted,
}

#[cfg(test)]
#[path = "book_sources_tests.rs"]
mod tests;
