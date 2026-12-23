//! "Import from <e-reader>": the books of a connected e-reader that a library does not
//! have, what the user can bring in, and the end of the import
//! ([`crate::calls::SyncCalls::import_device_books`]).

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::AddReport;

/// Why a book of an e-reader cannot come into a library.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CannotImport {
    /// The file has copy protection.
    Protected,
    /// The app does not read files of this format ("TXT").
    Format(String),
    /// The e-reader shows the book, and its file is only in the cloud of the store.
    Cloud,
    /// The e-reader lists the book, and its file is not there.
    Gone,
    /// The file does not read as a book.
    Damaged,
}

/// A book of an e-reader that the library does not have.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeviceImportBook {
    /// Names the book in the calls of the import. The path of its file on the e-reader; a
    /// path on the card starts with `card:`.
    pub key: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    /// The size of the file in bytes, if it is on the e-reader.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
    /// 0 to 100; `None` for a book that is not opened.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub percent_read: Option<f32>,
    /// Why the book cannot come in, as far as the list of the e-reader tells it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cannot: Option<CannotImport>,
}

/// The list of the sheet "Import from <e-reader>".
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct DeviceImportBooks {
    /// The books that the library does not have, by title: first the books that can come
    /// in, then the others.
    pub books: Vec<DeviceImportBook>,
    /// The count of the books of the e-reader that the library has.
    pub in_library: u32,
}

/// What the match of a book of an e-reader with the books of a library needs
/// ([`crate::calls::SyncCalls::device_book_matches`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceBookFacts {
    /// [`DeviceImportBook::key`].
    pub key: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    /// The entry of the book in the list that calibre keeps on the e-reader.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub calibre: Option<CalibreDeviceBook>,
}

/// An entry of the list that calibre keeps on an e-reader.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CalibreDeviceBook {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uuid: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<u64>,
    pub title: String,
    /// The authors with `, ` between them. `None` if the entry names no author.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub authors: Option<String>,
}

/// What the file of a book of an e-reader tells: whether it can come in, and its cover.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct DeviceImportLook {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cannot: Option<CannotImport>,
    /// A small picture of the cover on this computer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cover: Option<PathBuf>,
}

/// The end of an import from an e-reader.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct DeviceImportReport {
    /// The books that came in, that the library had already, and that wait for the review.
    pub report: AddReport,
    /// The books that did not come in, by title.
    pub not_imported: Vec<(String, CannotImport)>,
    /// The count of the chosen books.
    pub total: u32,
    /// True if the user stopped the import.
    pub stopped: bool,
    /// The fault that stopped the import: the e-reader left, or the disk is full. The books
    /// that were in by then stay.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fault: Option<String>,
}

impl DeviceImportReport {
    /// The count of the chosen books that the library holds now.
    pub fn in_library(&self) -> usize {
        self.report.added.len() + self.report.duplicates.len()
    }
}
