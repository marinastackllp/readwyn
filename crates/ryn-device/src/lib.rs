//! What every e-reader shares.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ryn_api::fault::Access;
use ryn_api::{
    AnnotationAnchor, AnnotationContext, AnnotationKind, AnnotationLocation, HighlightColor,
    Timestamp,
};
use unicode_normalization::UnicodeNormalization;

pub mod android_tolino;
pub mod backups;
pub mod calibre;
pub mod database;
pub mod drives;
pub mod facts;
pub mod files;
pub mod identity;
pub mod journal;
pub mod plan;
pub mod titles;
pub mod words;

/// The most bytes that the app reads of one book of a device, after decompression. The largest EPUB
/// of `corpus/` has about 19 MB.
pub const MAX_BOOK_SIZE: u64 = 2 * 1024 * 1024 * 1024;

/// Each highlight goes into the log, the cache, and the search index, so a crafted highlight of
/// many MB would fill the disk. A sync leaves out a longer one with a note.
pub const MAX_ANNOTATION_TEXT: usize = 64 * 1024;

impl DeviceAnnotation {
    pub fn within_text_limit(&self) -> bool {
        self.text.len() <= MAX_ANNOTATION_TEXT
            && self
                .note
                .as_ref()
                .is_none_or(|note| note.len() <= MAX_ANNOTATION_TEXT)
    }
}

/// The file system can report a name in NFD while the device database and calibre store it in NFC,
/// so every comparison of a path or a title uses NFC.
pub fn nfc(text: &str) -> String {
    text.nfc().collect()
}

pub fn squeeze(text: &str) -> String {
    text.chars()
        .filter(|&c| !ryn_parse::clean::is_unseen(c))
        .nfc()
        .filter(|c| !c.is_whitespace())
        .collect()
}

pub const CONTENT_PREFIX: &str = "file:///mnt/onboard/";
pub const CARD_PREFIX: &str = "file:///mnt/sd/";

#[derive(Debug, thiserror::Error)]
pub enum DeviceError {
    #[error("{path}: {source}")]
    Io {
        path: PathBuf,
        source: io::Error,
        access: Access,
    },
    #[error("{0}")]
    Invalid(String),
}

impl DeviceError {
    pub fn fault(&self) -> Option<ryn_api::fault::Fault> {
        match self {
            DeviceError::Io { source, access, .. } => {
                ryn_api::fault::Fault::of_device_io(source, *access)
            }
            _ => None,
        }
    }

    /// For the user: [`std::fmt::Display`] of an `Io` gives the path and the words of the system.
    pub fn message(&self) -> String {
        match self {
            DeviceError::Io {
                path,
                source,
                access,
            } => ryn_api::fault::device_io_error(path, source, *access).message,
            DeviceError::Invalid(reason) => reason.clone(),
        }
    }
}

pub fn read_error(path: &Path) -> impl FnOnce(io::Error) -> DeviceError + '_ {
    access_error(path, Access::Read)
}

pub fn write_error(path: &Path) -> impl FnOnce(io::Error) -> DeviceError + '_ {
    access_error(path, Access::Write)
}

fn access_error(path: &Path, access: Access) -> impl FnOnce(io::Error) -> DeviceError + '_ {
    move |source| DeviceError::Io {
        path: path.to_owned(),
        source,
        access,
    }
}

/// For a file of this computer: the error is never a fault of the e-reader.
pub fn mac_error(path: &Path) -> impl FnOnce(io::Error) -> DeviceError + '_ {
    move |error| {
        DeviceError::Invalid(match mac_fault(path, &error) {
            Some(fault) => fault.message(),
            None => ryn_api::fault::io_error(path, &error).message,
        })
    }
}

pub fn mac_fault(path: &Path, error: &io::Error) -> Option<ryn_api::fault::Fault> {
    use ryn_api::fault::Fault;
    Fault::of_io(path, error).or_else(|| {
        path.parent()
            .filter(|folder| !folder.as_os_str().is_empty())
            .and_then(files::probe_folder)
    })
}

#[derive(Debug, Clone, PartialEq)]
pub struct DeviceBook {
    pub path: String,
    pub on_card: bool,
    pub title: String,
    pub attribution: Option<String>,
    /// 0 unread, 1 reading, 2 finished.
    pub read_status: i64,
    pub percent_read: Option<f32>,
    pub last_read: Option<Timestamp>,
    pub time_spent_seconds: Option<u64>,
    pub rest_estimate_seconds: Option<u64>,
    /// Half stars, 2 to 10, and the time of the rating.
    pub rating: Option<(u8, Option<Timestamp>)>,
    pub in_database: bool,
    /// Exactly as the device database has it: its Unicode form can differ from `path`. Empty for a
    /// file without a row.
    pub content_id: String,
}

impl DeviceBook {
    pub fn key(&self) -> String {
        if self.on_card {
            // Not UI text: the key of a memory card.
            format!("card:{}", self.path)
        } else {
            self.path.clone()
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DeviceAnnotation {
    pub id: String,
    pub book_path: String,
    pub on_card: bool,
    pub kind: AnnotationKind,
    pub text: String,
    pub note: Option<String>,
    pub chapter_title: Option<String>,
    pub chapter_index: Option<u32>,
    pub chapter_progress: f32,
    pub position: String,
    pub created: Option<Timestamp>,
    pub modified: Option<Timestamp>,
    pub chapter_entry: Option<String>,
    pub start: Option<(String, u32)>,
    pub end: Option<(String, u32)>,
    /// `None` if the device gives no colour that the library has: the library colour then stays.
    pub color: Option<HighlightColor>,
    pub points: Option<(String, String)>,
    /// Only if `chapter_title` needs the place of the highlight in its file.
    pub headings: Option<Arc<FileHeadings>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FileHeadings {
    /// The title of the last heading before the file.
    pub before: Option<String>,
    /// In the order of the contents. A heading without an anchor is at the start of the file.
    pub headings: Vec<FileHeading>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FileHeading {
    pub anchor: Option<String>,
    pub title: String,
}

impl DeviceAnnotation {
    pub fn book_key(&self) -> String {
        if self.on_card {
            // Not UI text: the key of a memory card.
            format!("card:{}", self.book_path)
        } else {
            self.book_path.clone()
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Capture {
    pub context: AnnotationContext,
    pub anchor: Option<AnnotationAnchor>,
    pub location: Option<AnnotationLocation>,
    /// Only for a highlight with `DeviceAnnotation::headings`.
    pub chapter_title: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Membership {
    pub collection: String,
    pub content_id: String,
}

pub fn modified_text(at: Timestamp) -> String {
    let d = at.to_datetime();
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        d.year(),
        d.month() as u8,
        d.day(),
        d.hour(),
        d.minute(),
        d.second()
    )
}

#[cfg(test)]
#[path = "lib_mac_error_tests.rs"]
mod mac_error_tests;
