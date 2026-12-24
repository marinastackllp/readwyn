use std::fmt;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use unicode_normalization::UnicodeNormalization as _;

use crate::Timestamp;

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct LibraryId(pub String);

impl fmt::Display for LibraryId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// The ID can come from another computer: the name must always be one path component.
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
    /// Empty for a paired Mac below the level Admin.
    #[serde(default, skip_serializing_if = "path_is_empty")]
    pub data_folder: PathBuf,
}

fn path_is_empty(path: &std::path::Path) -> bool {
    path.as_os_str().is_empty()
}

impl LibraryInfo {
    pub fn without_path(self) -> LibraryInfo {
        LibraryInfo {
            data_folder: PathBuf::new(),
            ..self
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct LibraryStats {
    pub books: u32,
    pub size_bytes: u64,
    pub reclaimable_bytes: u64,
    pub removed_books: u32,
    pub compacted_at: Option<Timestamp>,
    /// `None` on the start-up disk.
    pub volume: Option<String>,
    /// True also if every book was removed and compacted.
    #[serde(default)]
    pub had_books: bool,
}

impl LibraryStats {
    pub fn can_compact(&self) -> bool {
        self.reclaimable_bytes > 0 || self.removed_books > 0
    }
}

pub fn library_name_key(name: &str) -> String {
    name.trim().nfc().collect::<String>().to_lowercase()
}

pub fn library_name_free(
    name: &str,
    libraries: &[LibraryInfo],
    renamed: Option<&LibraryId>,
) -> bool {
    let name = library_name_key(name);
    !name.is_empty()
        && !libraries
            .iter()
            .filter(|l| Some(&l.id) != renamed)
            .any(|l| library_name_key(&l.name) == name)
}

pub fn import_library_name(source: &std::path::Path) -> String {
    source
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| "calibre".to_owned())
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CalibreScan {
    pub source: PathBuf,
    pub books: u32,
    pub bytes: u64,
    pub seconds: u64,
    #[serde(default)]
    pub list: Vec<CalibreBook>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CalibreBook {
    pub id: crate::BookId,
    pub title: String,
    pub authors: Vec<String>,
    pub language: Option<String>,
    pub identifiers: std::collections::BTreeMap<String, String>,
    pub series: Option<(String, f64)>,
    pub comic: bool,
    pub uuid: Option<String>,
    pub seconds: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ImportInto {
    NewLibrary(String),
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
