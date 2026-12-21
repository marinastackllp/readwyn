//! What every e-reader shares. `ryn-kobo` and `ryn-kindle` use these parts, and neither
//! depends on the other: the books and the annotations of a device, its files
//! ([`files`]), the read of its SQLite database ([`database`]), its identity ([`identity`]), the marks of writes in progress and the free
//! space ([`facts`]), the backups of a guarded write ([`backups`]), the journal of a write
//! of several files ([`journal`]), the plan of one direction of a sync ([`plan`]), its saved
//! words ([`words`]), calibre's device files, and the matching of device books to library
//! books ([`calibre`]), and the book of an entry of an export file by its title
//! ([`titles`]). It also holds the storage of an Android Tolino and its file `notes.txt`
//! ([`android_tolino`]).

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

use std::io;
use std::path::{Path, PathBuf};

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

/// The most bytes that the app reads of one book of a device: all the entries of one EPUB
/// after decompression, or the file of a Kindle book. The largest EPUB of `corpus/` has
/// about 19 MB after decompression; the limit stops an archive of many entries just under
/// the limit of one entry (`docs/security.md`).
pub const MAX_BOOK_SIZE: u64 = 2 * 1024 * 1024 * 1024;

/// The most bytes of the text or the note of one highlight that a sync takes from a
/// device. A real highlight is a phrase or a few paragraphs, and a Kindle cuts a clipping
/// of a long selection. Each highlight that a sync takes goes into the log, the cache, and
/// the search index of the library, so a highlight of a crafted device file of many MB
/// would fill the disk. A longer highlight stays on the device: the sync leaves it out
/// with a note (`docs/security.md`).
pub const MAX_ANNOTATION_TEXT: usize = 64 * 1024;

impl DeviceAnnotation {
    /// True if the text and the note of the highlight each have at most
    /// [`MAX_ANNOTATION_TEXT`] bytes.
    pub fn within_text_limit(&self) -> bool {
        self.text.len() <= MAX_ANNOTATION_TEXT
            && self
                .note
                .as_ref()
                .is_none_or(|note| note.len() <= MAX_ANNOTATION_TEXT)
    }
}

/// Brings text into composed Unicode form (NFC). The file system can report a name in
/// decomposed form (NFD) while the device database and calibre store it composed; for
/// Tamil, `ோ` decomposes into `ெ` + `ா`. Every path and title comparison uses NFC.
pub fn nfc(text: &str) -> String {
    text.nfc().collect()
}

/// The text without whitespace, in composed form (NFC): the key that compares the text of
/// two forms of one highlight, whose spaces can differ (`docs/devices/kindle.md`).
pub fn squeeze(text: &str) -> String {
    text.nfc().filter(|c| !c.is_whitespace()).collect()
}

pub const CONTENT_PREFIX: &str = "file:///mnt/onboard/";
pub const CARD_PREFIX: &str = "file:///mnt/sd/";

#[derive(Debug, thiserror::Error)]
pub enum DeviceError {
    #[error("{path}: {source}")]
    Io { path: PathBuf, source: io::Error },
    #[error("{0}")]
    Invalid(String),
}

impl DeviceError {
    /// The fault of the computer that gave this error, if one did: the e-reader left, its
    /// disk became read-only or full (`docs/storage.md`, "Faults of the computer").
    pub fn fault(&self) -> Option<ryn_api::fault::Fault> {
        match self {
            DeviceError::Io { source, .. } => ryn_api::fault::Fault::of_device_io(source),
            _ => None,
        }
    }
}

pub fn io_error(path: &Path) -> impl FnOnce(io::Error) -> DeviceError + '_ {
    move |source| DeviceError::Io {
        path: path.to_owned(),
        source,
    }
}

/// The error of a file or a folder of this computer in a step of an e-reader (a backup or a
/// journal in `kobo-backups`): the message of its fault of the computer
/// (`ryn_api::fault::Fault::of_io`), never a fault of the e-reader. If the words of the error
/// tell no fault, a probe of the folder of `path` finds it ([`files::probe_folder`]): a
/// folder that is gone gives `fault-folder-gone`. If neither the words nor the probe find a
/// fault, the error keeps its path and its words (`ryn_api::fault::io_error`).
pub fn mac_error(path: &Path) -> impl FnOnce(io::Error) -> DeviceError + '_ {
    move |error| {
        DeviceError::Invalid(match mac_fault(path, &error) {
            Some(fault) => fault.message(),
            None => ryn_api::fault::io_error(path, &error).message,
        })
    }
}

/// The fault of the computer of an error of the file or the folder `path` of this computer,
/// as [`mac_error`] finds it: the fault that the words of the error tell
/// (`ryn_api::fault::Fault::of_io`), or, if they tell no fault, the fault that a probe of
/// the folder of `path` finds ([`files::probe_folder`]). A disk error that the system names
/// (EIO on Linux and macOS; a CRC or device error on Windows) stays a disk error, also where
/// the disk lost the folder of `path`. `None` if neither finds a fault. It
/// is never a fault of the e-reader.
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
    /// The path relative to the storage root, for example `Books/Dune.epub`.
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
    /// Half stars, 2 to 10, and the time the rating was set.
    pub rating: Option<(u8, Option<Timestamp>)>,
    /// False for a file that the Kobo has not imported yet: it was copied after the last
    /// eject, so the device database has no row for it.
    pub in_database: bool,
    /// The book's `ContentID` exactly as the device database has it (its Unicode form
    /// can differ from `path`). Empty for a file without a row.
    pub content_id: String,
}

impl DeviceBook {
    /// The key under which the library records where the device keeps the book. A card
    /// path starts with `card:`; FAT file names cannot hold a colon, so the key is
    /// unambiguous.
    pub fn key(&self) -> String {
        if self.on_card {
            // Not UI text: the key of a memory card.
            format!("card:{}", self.path)
        } else {
            self.path.clone()
        }
    }
}

/// A highlight, or a highlight with a note, from the device's `Bookmark` table.
#[derive(Debug, Clone, PartialEq)]
pub struct DeviceAnnotation {
    /// The `BookmarkID`.
    pub id: String,
    /// The book path relative to its storage root, as in [`DeviceBook::path`].
    pub book_path: String,
    pub on_card: bool,
    pub kind: AnnotationKind,
    pub text: String,
    pub note: Option<String>,
    pub chapter_title: Option<String>,
    pub chapter_index: Option<u32>,
    pub chapter_progress: f32,
    /// The device's start and end position, kept as they are.
    pub position: String,
    pub created: Option<Timestamp>,
    pub modified: Option<Timestamp>,
    /// The chapter file inside the book's KEPUB.
    pub chapter_entry: Option<String>,
    /// The `kobo.*` span where the highlight starts, and the offset in it.
    pub start: Option<(String, u32)>,
    pub end: Option<(String, u32)>,
    /// The colour, converted from the `Color` column (on a Kobo, `ryn_kobo::color`), or
    /// from the colour value of a Kindle highlight (firmware 5.18.1 and later). `None` if
    /// the device gives no colour that the library has: the library colour then stays.
    pub color: Option<HighlightColor>,
    /// For a highlight in an EPUB (not a KEPUB): the start and end points, for example
    /// `/1/4/2/1:10` (see `ryn_formats::point_for`).
    pub points: Option<(String, String)>,
}

impl DeviceAnnotation {
    /// The key of the book, as in [`DeviceBook::key`].
    pub fn book_key(&self) -> String {
        if self.on_card {
            // Not UI text: the key of a memory card.
            format!("card:{}", self.book_path)
        } else {
            self.book_path.clone()
        }
    }
}

/// What a sync stores about a highlight besides the device's own data.
#[derive(Debug, Clone, PartialEq)]
pub struct Capture {
    pub context: AnnotationContext,
    /// The position in the library's EPUB, if the highlight text is there exactly.
    pub anchor: Option<AnnotationAnchor>,
    pub location: Option<AnnotationLocation>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Membership {
    /// The collection name, as `Shelf.Name` has it.
    pub collection: String,
    /// The book's `ContentID`, for example `file:///mnt/onboard/Books/A - B.kepub.epub`.
    pub content_id: String,
}

/// `2026-10-03T20:19:47Z`: UTC with `Z`, as the `DateModified` of a Kobo. With `-` for each
/// `:`, it is the name of a backup folder ([`backups`]).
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
