//! A library: its ID, its figures, the rules of its name, the import of a calibre library,
//! and the report of a compaction.

use std::fmt;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::Timestamp;

/// The identifier of a library. It is stable for the life of the library data folder.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct LibraryId(pub String);

impl fmt::Display for LibraryId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// The name of the folder of a library or a server with the ID `id`: always one path
/// component, also for an ID that another computer sent. ASCII letters, digits, and '-' stay,
/// so the folder of a real ID has the ID as its name.
pub fn id_folder_name(id: &str) -> String {
    if id.is_empty() {
        return "_".to_owned();
    }
    id.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LibraryInfo {
    pub id: LibraryId,
    pub name: String,
    /// The data folder of the library on the Mac of the server. Empty, and not on the wire,
    /// for a paired Mac below the level Admin ([`LibraryInfo::without_path`]).
    #[serde(default, skip_serializing_if = "path_is_empty")]
    pub data_folder: PathBuf,
}

fn path_is_empty(path: &std::path::Path) -> bool {
    path.as_os_str().is_empty()
}

impl LibraryInfo {
    /// The library without its data folder: a path of the owner's Mac goes to no paired Mac
    /// below the level Admin.
    pub fn without_path(self) -> LibraryInfo {
        LibraryInfo {
            data_folder: PathBuf::new(),
            ..self
        }
    }
}

/// The figures of one library, for the library switcher and Settings › Libraries.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct LibraryStats {
    /// The books of the library. Removed books do not count.
    pub books: u32,
    /// The size of the data folder (the log and the blobs), in bytes.
    pub size_bytes: u64,
    /// The bytes that [`crate::calls::LibraryCalls::compact`] frees: the files that only
    /// removed books use.
    pub reclaimable_bytes: u64,
    /// The removed books that wait for compaction.
    pub removed_books: u32,
    /// The time of the last compaction. `None` if the library was never compacted.
    pub compacted_at: Option<Timestamp>,
    /// The name of the volume that holds the data folder, if it is not the start-up
    /// disk, for example "Shelf" for `/Volumes/Shelf/...`.
    pub volume: Option<String>,
    /// True if the library ever had a book: also a book that was removed and compacted.
    /// The library then says "No books", not "No books yet".
    #[serde(default)]
    pub had_books: bool,
}

impl LibraryStats {
    pub fn can_compact(&self) -> bool {
        self.reclaimable_bytes > 0 || self.removed_books > 0
    }
}

/// True if a new library, or the library `renamed`, can take `name`: the trimmed name has
/// a character, and no other library has it, without regard to case.
pub fn library_name_free(
    name: &str,
    libraries: &[LibraryInfo],
    renamed: Option<&LibraryId>,
) -> bool {
    let name = name.trim().to_lowercase();
    !name.is_empty()
        && !libraries
            .iter()
            .filter(|l| Some(&l.id) != renamed)
            .any(|l| l.name.trim().to_lowercase() == name)
}

/// The name of a new library for the calibre library at `source`: the folder name.
pub fn import_library_name(source: &std::path::Path) -> String {
    source
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| "calibre".to_owned())
}

/// What a calibre library holds, before an import.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CalibreScan {
    pub source: PathBuf,
    pub books: u32,
    /// The bytes of the book files and covers that the import copies.
    pub bytes: u64,
    /// The estimated time of the import, in seconds: `SECONDS_PER_BOOK` of `ryn-core` for each
    /// book, the copy of its bytes at `COPY_BYTES_PER_SECOND`, and `SECONDS_PER_CONVERSION` for
    /// each file that converts to EPUB 3.
    pub seconds: u64,
    /// The books, in the order of their calibre IDs. The sheet "Import from calibre"
    /// compares them with the books of a library that has books
    /// ([`crate::calls::LibraryCalls::calibre_matches`]).
    #[serde(default)]
    pub list: Vec<CalibreBook>,
}

/// A book of a calibre library, as the scan reads it: what the sheet "Import from
/// calibre" lists, and what a match with the books of a library reads.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CalibreBook {
    /// The ID of the book in calibre: [`crate::calls::LibraryCalls::start_import`] leaves
    /// out the books of its `skip` by this ID. A new library, or a library that never had
    /// a book, keeps it as the ID of the book.
    pub id: crate::BookId,
    pub title: String,
    /// The authors as the import stores them ([`crate::author_name::first_name_first`]).
    pub authors: Vec<String>,
    /// The first language of the book, as calibre stores it.
    pub language: Option<String>,
    /// The identifiers that a match reads: `isbn`, `openlibrary`, and `openlibrary_work`.
    pub identifiers: std::collections::BTreeMap<String, String>,
    /// The series and the number of the book in it.
    pub series: Option<(String, f64)>,
    /// True if every file of the book is a comic archive: the book matches only a comic.
    pub comic: bool,
    /// The UUID of the book in calibre. A book of an earlier import of the same calibre
    /// library has it (`ryn_importer::CALIBRE_UUID`).
    pub uuid: Option<String>,
    /// The estimated time of its import, in seconds.
    pub seconds: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ImportInto {
    NewLibrary(String),
    /// A library of the server. In a library that never had a book, each book keeps its
    /// calibre ID; in a library that had books, each book gets a new ID after the highest
    /// ID of the library.
    Library(LibraryId),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImportReport {
    pub library: LibraryInfo,
    pub source: PathBuf,
    pub books_imported: u32,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CompactReport {
    pub books_purged: u32,
    pub segments_rewritten: u32,
    pub blobs_deleted: u32,
}
