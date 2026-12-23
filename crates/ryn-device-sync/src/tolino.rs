use ryn_text::text;
use std::collections::HashSet;

use ryn_api::{ApiResult, DeviceFeature, Format, UnavailableFeature};
use ryn_device::android_tolino::{AndroidTolino, notes};
use ryn_device::calibre::{CalibreEntry, CalibreIndex};
use ryn_device::files::FileFinder;
use ryn_device::titles::{NamedBook, TitleRule, by_title};
use ryn_device::{DeviceAnnotation, DeviceBook};

use crate::ereader::device_error;

pub(crate) struct TolinoState {
    pub books: Vec<DeviceBook>,
    pub calibre: Vec<CalibreEntry>,
    pub annotations: Vec<DeviceAnnotation>,
    pub unknown: usize,
    /// The highlights of `notes.txt` whose book is no file of the storage.
    pub no_book: usize,
    pub shared: HashSet<String>,
}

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

/// A book without its author would match a library book of the same title by another author.
pub(crate) fn list_books(
    tolino: &AndroidTolino,
    paths: Vec<String>,
    calibre: &[CalibreEntry],
) -> Vec<DeviceBook> {
    named_books(tolino, paths, calibre, false)
        .into_iter()
        .map(|(book, _)| book)
        .collect()
}

/// `notes.txt` has the title of the package also for a book that calibre renamed:
/// `every_package` reads it for the names.
fn named_books(
    tolino: &AndroidTolino,
    paths: Vec<String>,
    calibre: &[CalibreEntry],
    every_package: bool,
) -> Vec<(DeviceBook, NamedBook)> {
    let calibre = CalibreIndex::new(calibre);
    let mut finder = FileFinder::new();
    paths
        .into_iter()
        .map(|path| {
            let entry = calibre.get(false, &path);
            let title = entry.map(|e| e.title.clone()).filter(|t| !t.is_empty());
            let author = entry.and_then(|e| e.authors.clone());
            let (package_title, package_authors) =
                if every_package || title.is_none() || author.is_none() {
                    package_names(tolino, &path, &mut finder)
                } else {
                    (None, Vec::new())
                };
            let stem = file_stem(&path);
            let titles: Vec<String> = title.into_iter().chain(package_title).collect();
            let authors: Vec<String> = author.into_iter().chain(package_authors).collect();
            let book = DeviceBook {
                title: titles.first().unwrap_or(&stem).clone(),
                attribution: authors.first().cloned(),
                on_card: false,
                read_status: 0,
                percent_read: None,
                last_read: None,
                time_spent_seconds: None,
                rest_estimate_seconds: None,
                rating: None,
                in_database: true,
                content_id: path.clone(),
                path: path.clone(),
            };
            let named = NamedBook {
                path,
                names: [vec![stem], titles].concat(),
                authors,
            };
            (book, named)
        })
        .collect()
}

/// The title and the authors of the package of the EPUB at `path`. A file that is no
/// EPUB, that does not read, or whose parse panics gives none.
fn package_names(
    tolino: &AndroidTolino,
    path: &str,
    finder: &mut FileFinder,
) -> (Option<String>, Vec<String>) {
    if !path.to_ascii_lowercase().ends_with(".epub") {
        return (None, Vec::new());
    }
    let Some(file) = tolino.find_book_file(path, finder) else {
        return (None, Vec::new());
    };
    let read = std::panic::catch_unwind(|| ryn_formats::read_metadata(&file, Format::Epub).ok());
    match read.ok().flatten() {
        Some(meta) => (meta.title.filter(|t| !t.trim().is_empty()), meta.authors),
        None => (None, Vec::new()),
    }
}

fn file_stem(path: &str) -> String {
    std::path::Path::new(path)
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// What a sync reads: the books, the list of calibre, and the highlights of `notes.txt`.
/// An entry goes to its book by its title and its author ([`by_title`]): the title of the
/// entry is the title of the package, the title of calibre, or the name of the file. A fault
/// of the disk at a read of
/// `notes.txt` or of the list of calibre stops the plan with the fault: a sync never takes
/// the entries as gone.
pub(crate) fn read_state(tolino: &AndroidTolino) -> ApiResult<TolinoState> {
    let calibre = ryn_device::calibre::read_calibre_list_checked(&tolino.mount, false)
        .map_err(device_error)?;
    let mut found = tolino.notes_checked().map_err(device_error)?;
    let paths = tolino.book_paths_checked().map_err(device_error)?;
    let (books, names): (Vec<DeviceBook>, Vec<NamedBook>) =
        named_books(tolino, paths, &calibre, true)
            .into_iter()
            .unzip();
    ryn_device::titles::join_titles_with_brackets(
        found
            .entries
            .iter_mut()
            .map(|e| (&mut e.title, &mut e.author)),
        &names,
    );
    let by_book = by_title(
        &found.entries,
        |e| (e.title.as_str(), e.author.as_deref()),
        &names,
        TitleRule::Whole,
    );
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
        no_book: notes::annotations("", &by_book.without_book).len(),
        shared: by_book.shared,
    })
}

#[cfg(test)]
#[path = "tolino_folder_read_faults_tests.rs"]
mod folder_read_faults_tests;

#[cfg(test)]
#[path = "tolino_tests.rs"]
mod tests;
