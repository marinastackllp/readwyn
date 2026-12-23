//! An Android Tolino as an e-reader of the sync: the books on its storage, the highlights
//! and notes of its file `notes.txt`, and the parts that it lacks
//! (`docs/devices/kobo.md`, "The Android Tolinos"). The device keeps its library and its
//! reading data in a database inside the device, so a sync reads only `notes.txt`, and
//! Readwyn → Device carries nothing: a send puts the books on the device.

use ryn_text::text;
use std::collections::HashSet;

use ryn_api::{ApiResult, DeviceFeature, Format, UnavailableFeature};
use ryn_device::android_tolino::{AndroidTolino, notes};
use ryn_device::calibre::{CalibreEntry, CalibreIndex};
use ryn_device::{DeviceAnnotation, DeviceBook};

use crate::ereader::device_error;

/// What a sync reads from an Android Tolino.
pub(crate) struct TolinoState {
    pub books: Vec<DeviceBook>,
    pub calibre: Vec<CalibreEntry>,
    pub annotations: Vec<DeviceAnnotation>,
    /// The entries of `notes.txt` whose form the parser does not know
    /// (`ryn_device::android_tolino::notes::Notes::unknown`).
    pub unknown: usize,
    /// The paths of the books with an entry that names two books
    /// ([`ryn_device::titles::ByTitle::shared`]).
    pub shared: HashSet<String>,
}

/// The parts of the sync that an Android Tolino lacks, each with its reason, in the order of
/// the list "Not available on this Tolino": Model, Firmware (only if the device does not
/// tell it), Progress, Reading status, Rating, Time read, Highlight colours, Highlight
/// deletions, Highlights and notes to the device, My Words, and Shelves as collections. A
/// firmware before 1.8.2, or a firmware that the device does not tell, makes no collection
/// of a folder: then a send puts every book in `Books/`.
pub(crate) fn unavailable(tolino: &AndroidTolino) -> Vec<UnavailableFeature> {
    let item = |feature, reason: &str| UnavailableFeature {
        feature,
        reason: reason.to_owned(),
    };
    let mut out = vec![item(DeviceFeature::Model, text!("core-tolino-lacks-model"))];
    if tolino.firmware.is_none() {
        out.push(item(
            DeviceFeature::Firmware,
            text!("core-tolino-lacks-firmware"),
        ));
    }
    out.extend([
        item(DeviceFeature::Progress, text!("core-tolino-lacks-progress")),
        item(DeviceFeature::Status, text!("core-tolino-lacks-status")),
        item(DeviceFeature::Rating, text!("core-tolino-lacks-rating")),
        item(DeviceFeature::TimeSpent, text!("core-tolino-lacks-time")),
        item(
            DeviceFeature::HighlightColors,
            text!("core-tolino-lacks-colours"),
        ),
        item(
            DeviceFeature::HighlightDeletions,
            text!("core-tolino-lacks-deletions"),
        ),
        item(
            DeviceFeature::HighlightsToDevice,
            text!("core-tolino-lacks-highlights-to-device"),
        ),
        item(DeviceFeature::MyWords, text!("core-tolino-lacks-words")),
        item(
            DeviceFeature::Collections,
            match tolino.takes_shelves() {
                Some(true) => text!("core-tolino-lacks-collections"),
                Some(false) => text!("core-tolino-lacks-collections-old"),
                None => text!("core-tolino-lacks-collections-unknown"),
            },
        ),
    ]);
    out
}

/// The books on the storage ([`AndroidTolino::book_paths`]). The title and the author come,
/// each on its own, from the list of calibre, else from the package of an EPUB, else the
/// title is the name of the file. A book without its author would match a library book of
/// the same title by another author ([`ryn_device::calibre::match_books`]). The device adds
/// every file of a searched folder, so each book counts as one that the device has.
pub(crate) fn list_books(tolino: &AndroidTolino, calibre: &[CalibreEntry]) -> Vec<DeviceBook> {
    let calibre = CalibreIndex::new(calibre);
    tolino
        .book_paths()
        .into_iter()
        .map(|path| {
            let entry = calibre.get(false, &path);
            let mut title = entry.map(|e| e.title.clone()).filter(|t| !t.is_empty());
            let mut author = entry.and_then(|e| e.authors.clone());
            if title.is_none() || author.is_none() {
                let package = package_names(tolino, &path);
                title = title.or(package.0);
                author = author.or(package.1);
            }
            DeviceBook {
                title: title.unwrap_or_else(|| file_stem(&path)),
                attribution: author,
                on_card: false,
                read_status: 0,
                percent_read: None,
                last_read: None,
                time_spent_seconds: None,
                rest_estimate_seconds: None,
                rating: None,
                in_database: true,
                content_id: path.clone(),
                path,
            }
        })
        .collect()
}

/// The title and the first author of the package of the EPUB at `path`. A file that is no
/// EPUB, that does not read, or whose parse panics gives none (`docs/security.md`).
fn package_names(tolino: &AndroidTolino, path: &str) -> (Option<String>, Option<String>) {
    if !path.to_ascii_lowercase().ends_with(".epub") {
        return (None, None);
    }
    let file = tolino.mount.join(path);
    let read = std::panic::catch_unwind(|| ryn_formats::read_metadata(&file, Format::Epub).ok());
    match read.ok().flatten() {
        Some(meta) => (
            meta.title.filter(|t| !t.trim().is_empty()),
            meta.authors.into_iter().next(),
        ),
        None => (None, None),
    }
}

fn file_stem(path: &str) -> String {
    std::path::Path::new(path)
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// What a sync reads: the books, the list of calibre, and the highlights of `notes.txt`.
/// An entry goes to its book by its title, as an entry of `My Clippings.txt` of a Kindle
/// ([`ryn_device::titles::by_title`]): the title of the entry names the title of the
/// package, the title of calibre, or the name of the file. A fault of the disk at a read of
/// `notes.txt` or of the list of calibre stops the plan with the fault: a sync never takes
/// the entries as gone (`docs/storage.md`, "Faults of the computer").
pub(crate) fn read_state(tolino: &AndroidTolino) -> ApiResult<TolinoState> {
    let calibre = ryn_device::calibre::read_calibre_list_checked(&tolino.mount, false)
        .map_err(device_error)?;
    let found = tolino.notes_checked().map_err(device_error)?;
    let books = list_books(tolino, &calibre);
    let names: Vec<(String, Vec<String>)> = books
        .iter()
        .map(|book| {
            let mut names = vec![file_stem(&book.path)];
            if book.title != names[0] {
                names.push(book.title.clone());
            }
            (book.path.clone(), names)
        })
        .collect();
    let by_book = ryn_device::titles::by_title(&found.entries, |e| e.title.as_str(), &names);
    let mut annotations = Vec::new();
    for book in &books {
        if let Some(entries) = by_book.found.get(&book.path) {
            annotations.extend(notes::annotations(&book.path, entries));
        }
    }
    Ok(TolinoState {
        books,
        calibre,
        annotations,
        unknown: found.unknown,
        shared: by_book.shared,
    })
}
