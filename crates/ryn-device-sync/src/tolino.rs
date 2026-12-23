use ryn_text::text;
use std::collections::{HashMap, HashSet};

use ryn_api::{ApiResult, BookId, DeviceFeature, Format, UnavailableFeature};
use ryn_device::android_tolino::{AndroidTolino, notes};
use ryn_device::calibre::{CalibreEntry, CalibreIndex};
use ryn_device::files::FileFinder;
use ryn_device::titles::{NamedBook, TitleRule, by_title, title_key};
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

/// For each of `books`, the path of the first one with its title and its author. A file
/// without an author counts to the one author that the files of its title name. If none of
/// them names an author, each file stays a book of its own: they can be different books.
fn copies(books: &[DeviceBook]) -> Vec<String> {
    let author_of = |book: &DeviceBook| {
        let key = title_key(book.attribution.as_deref().unwrap_or_default());
        let mut words: Vec<&str> = key.split(' ').collect();
        words.sort_unstable();
        words.join(" ")
    };
    let mut authors: HashMap<String, HashSet<String>> = HashMap::new();
    for book in books {
        let known = authors.entry(title_key(&book.title)).or_default();
        known.extend(Some(author_of(book)).filter(|a| !a.is_empty()));
    }
    let mut first: HashMap<(String, String), &str> = HashMap::new();
    books
        .iter()
        .map(|book| {
            let title = title_key(&book.title);
            if title.is_empty() {
                return book.path.clone();
            }
            let known = authors.get(&title).map_or(0, HashSet::len);
            if known == 0 {
                return book.path.clone();
            }
            let author = if known == 1 {
                String::new()
            } else {
                author_of(book)
            };
            (*first.entry((title, author)).or_insert(&book.path)).to_owned()
        })
        .collect()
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
    let copy_of = copies(&books);
    let mut one_of_each: Vec<NamedBook> = Vec::new();
    let mut place: HashMap<&str, usize> = HashMap::new();
    for (named, first) in names.into_iter().zip(&copy_of) {
        match place.get(first.as_str()) {
            Some(&at) => {
                one_of_each[at].names.extend(named.names);
                one_of_each[at].authors.extend(named.authors);
            }
            None => {
                place.insert(first, one_of_each.len());
                one_of_each.push(named);
            }
        }
    }
    ryn_device::titles::join_titles_with_brackets(
        found
            .entries
            .iter_mut()
            .map(|e| (&mut e.title, &mut e.author)),
        &one_of_each,
    );
    let by_book = by_title(
        &found.entries,
        |e| (e.title.as_str(), e.author.as_deref()),
        &one_of_each,
        TitleRule::Whole,
    );
    let mut annotations = Vec::new();
    let mut shared = HashSet::new();
    for (book, first) in books.iter().zip(&copy_of) {
        if let Some(entries) = by_book.found.get(first) {
            annotations.extend(notes::annotations(&book.path, entries));
        }
        if by_book.shared.contains(first) {
            shared.insert(book.path.clone());
        }
    }
    Ok(TolinoState {
        books,
        calibre,
        annotations,
        unknown: found.unknown,
        no_book: notes::annotations("", &by_book.without_book).len(),
        shared,
    })
}

/// Takes each highlight out of `by_book` that came to files of two books of the library, and
/// gives the keys of these files. [`copies`] does not know the library, which can have two
/// books of one title and one author.
pub(crate) fn leave_out_of_two_books(
    matches: &[(BookId, &DeviceBook)],
    by_book: &mut HashMap<String, Vec<&DeviceAnnotation>>,
) -> HashSet<String> {
    let mut book_of: HashMap<&str, BookId> = HashMap::new();
    let mut of_two: HashSet<&str> = HashSet::new();
    for (book, file) in matches {
        for highlight in by_book.get(&file.key()).into_iter().flatten() {
            if book_of.entry(&highlight.id).or_insert(*book) != book {
                of_two.insert(&highlight.id);
            }
        }
    }
    let mut files = HashSet::new();
    for (key, highlights) in by_book {
        let before = highlights.len();
        highlights.retain(|highlight| !of_two.contains(highlight.id.as_str()));
        if highlights.len() < before {
            files.insert(key.clone());
        }
    }
    files
}

#[cfg(test)]
#[path = "tolino_folder_read_faults_tests.rs"]
mod folder_read_faults_tests;

#[cfg(test)]
#[path = "tolino_tests.rs"]
mod tests;
