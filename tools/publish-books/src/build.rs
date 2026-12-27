use std::collections::{HashMap, HashSet};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use ryn_api::{BookEntry, FileHash, Format};
use ryn_book_sources::{check_cover, list};

use crate::layout::{Layout, source_file};

const COVER_WIDTH: u32 = 480;

/// The `added` of each entry until `upload` sets it: only the live list and the day of the upload
/// give the right one.
pub const NOT_PUBLISHED: &str = "1970-01-01";

#[derive(Debug, PartialEq, Eq)]
pub struct BadBook {
    pub path: PathBuf,
    pub reasons: Vec<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum BuildError {
    #[error("{0}")]
    Stopped(String),
    #[error("no book list, because of these books:{}", lines(.0))]
    Books(Vec<BadBook>),
}

fn lines(books: &[BadBook]) -> String {
    let mut out = String::new();
    for book in books {
        out.push_str(&format!("\n{}", book.path.display()));
        for reason in &book.reasons {
            out.push_str(&format!("\n  {reason}"));
        }
    }
    out
}

fn stopped<E: fmt::Display>(path: &Path) -> impl FnOnce(E) -> BuildError {
    move |e| BuildError::Stopped(format!("{}: {e}", path.display()))
}

pub fn build(layout: &Layout, list: &Path, out: &Path) -> Result<Vec<BookEntry>, BuildError> {
    refuse_a_checkout(out)?;
    // First: after a failed build, `upload` must not find the list of an older one.
    let list_path = layout.list_path(out);
    match fs::remove_file(&list_path) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            return Err(stopped(&list_path)(e));
        }
        _ => {}
    }
    let text = fs::read_to_string(list).map_err(stopped(list))?;
    let paths = text.lines().map(str::trim).filter(|line| !line.is_empty());

    let mut entries: Vec<BookEntry> = Vec::new();
    let mut bad: Vec<BadBook> = Vec::new();
    let mut by_file: HashMap<FileHash, PathBuf> = HashMap::new();
    let mut by_id: HashMap<String, PathBuf> = HashMap::new();
    for path in paths.map(PathBuf::from) {
        let mut reasons = Vec::new();
        match read_book(layout, &path, out)? {
            Ok(entry) => {
                if let Some(first) = by_file.get(&entry.epub.sha256) {
                    reasons.push(format!("it is the same file as {}", first.display()));
                } else if let Some(first) = by_id.get(&entry.id) {
                    reasons.push(format!(
                        "it has the same unique identifier as {}",
                        first.display()
                    ));
                }
                by_file
                    .entry(entry.epub.sha256.clone())
                    .or_insert_with(|| path.clone());
                by_id
                    .entry(entry.id.clone())
                    .or_insert_with(|| path.clone());
                entries.push(entry);
            }
            Err(faults) => reasons = faults,
        }
        if !reasons.is_empty() {
            bad.push(BadBook { path, reasons });
        }
    }
    if !bad.is_empty() {
        return Err(BuildError::Books(bad));
    }

    let bytes = list::write_list(&entries).map_err(stopped(&list_path))?;
    remove_old_files(layout, out, &entries)?;
    write(&list_path, &bytes)?;
    Ok(entries)
}

/// The files of OUT have no extension, so a commit of them into a public repository is easy to
/// miss.
fn refuse_a_checkout(out: &Path) -> Result<(), BuildError> {
    let full = std::path::absolute(out).map_err(stopped(out))?;
    match full.ancestors().find(|dir| dir.join(".git").exists()) {
        Some(dir) => Err(stopped(out)(format!(
            "it is in the git checkout {}: choose another folder",
            dir.display()
        ))),
        None => Ok(()),
    }
}

fn write(path: &Path, bytes: &[u8]) -> Result<(), BuildError> {
    if ryn_api::fs_temp::holds(path, bytes) {
        return Ok(());
    }
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder).map_err(stopped(folder))?;
    }
    ryn_api::fs_temp::replace(path, bytes).map_err(stopped(path))
}

/// The outer error is a fault of OUT, and the inner one gives the faults of the book.
fn read_book(
    layout: &Layout,
    path: &Path,
    out: &Path,
) -> Result<Result<BookEntry, Vec<String>>, BuildError> {
    if !path.is_absolute() {
        return Ok(Err(vec!["the path is not absolute".to_owned()]));
    }
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(e) => return Ok(Err(vec![format!("it does not read: {e}")])),
    };
    let epub = source_file(&bytes);
    // The fields come from the copy, so the entry describes exactly the file that `upload` sends.
    let copy = layout.file_path(out, &epub.sha256);
    write(&copy, &bytes)?;
    let facts = match Facts::read(&copy) {
        Ok(facts) => facts,
        Err(e) => return Ok(Err(vec![e])),
    };

    let mut reasons = Vec::new();
    let mut needed = |found: bool, what: &str| {
        if !found {
            reasons.push(format!("it has no {what}"));
        }
    };
    let language = facts.metadata.languages.first().cloned();
    let title = facts.metadata.title.clone();
    let description = facts.metadata.description.as_deref();
    let description = description.map(ryn_api::details::description_text);
    let description = description.filter(|text| !text.trim().is_empty());
    let id = facts.details.identifier.as_deref().map(entry_id);
    let id = id.filter(|id| !id.is_empty());
    needed(title.is_some(), "title");
    needed(description.is_some(), "description");
    needed(!facts.metadata.subjects.is_empty(), "genre (`dc:subject`)");
    needed(language.is_some(), "language");
    needed(facts.metadata.cover.is_some(), "cover");
    needed(facts.words > 0, "text");
    needed(id.is_some(), "unique identifier");
    let cover = match facts.metadata.cover.map(|cover| cover_jpeg(&cover.bytes)) {
        Some(Ok(bytes)) => Some(bytes),
        Some(Err(reason)) => {
            reasons.push(reason);
            None
        }
        None => None,
    };
    let (Some(id), Some(title), Some(description), Some(language), Some(cover)) =
        (id, title, description, language, cover)
    else {
        return Ok(Err(reasons));
    };
    if !reasons.is_empty() {
        return Ok(Err(reasons));
    }

    let cover_file = source_file(&cover);
    if let Err(e) = check_cover(&cover_file, &cover) {
        return Ok(Err(vec![format!("the cover: {e}")]));
    }
    let entry = BookEntry {
        id,
        title,
        subtitle: facts.details.subtitle,
        authors: facts.metadata.authors,
        translators: facts.details.translators,
        year: ryn_api::details::pubdate_year(facts.metadata.pubdate.as_deref())
            .and_then(|year| year.parse().ok()),
        language,
        description,
        genres: facts.metadata.subjects,
        words: facts.words,
        added: NOT_PUBLISHED.to_owned(),
        epub,
        cover: cover_file,
    };
    let entry = match list::check_entry(entry) {
        Ok(entry) => entry,
        Err(fault) => return Ok(Err(vec![fault.to_string()])),
    };
    write(&layout.file_path(out, &entry.cover.sha256), &cover)?;
    Ok(Ok(entry))
}

struct Facts {
    metadata: ryn_formats::EmbeddedMetadata,
    details: ryn_formats::WorkDetails,
    words: u64,
}

impl Facts {
    fn read(epub: &Path) -> Result<Facts, String> {
        let faulty = |e: ryn_formats::FormatError| format!("it does not read as a book: {e}");
        match ryn_formats::detect_format_checked(epub) {
            Ok(Some(Format::Epub)) => {}
            Ok(_) => return Err("it is not an EPUB file".to_owned()),
            Err(e) => return Err(format!("it does not read: {e}")),
        }
        Ok(Facts {
            metadata: ryn_formats::read_metadata(epub, Format::Epub).map_err(faulty)?,
            details: ryn_formats::Epub::open(epub)
                .map_err(faulty)?
                .work_details(),
            words: ryn_formats::word_count(epub, Format::Epub).map_err(faulty)?,
        })
    }
}

fn cover_jpeg(bytes: &[u8]) -> Result<Vec<u8>, String> {
    match ryn_covers::jpeg_of_width(bytes, COVER_WIDTH) {
        Ok(Some(cover)) => Ok(cover.bytes),
        Ok(None) => Err(format!("its cover is narrower than {COVER_WIDTH} px")),
        Err(e) => Err(format!("its cover does not decode: {e}")),
    }
}

/// An ID has only lowercase letters, digits, and `-`.
fn entry_id(identifier: &str) -> String {
    let lower = identifier.to_ascii_lowercase();
    let name = lower.strip_prefix("urn:uuid:").unwrap_or(&lower);
    name.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

/// Only files with a name that this program gives: OUT can be any folder.
fn remove_old_files(layout: &Layout, out: &Path, entries: &[BookEntry]) -> Result<(), BuildError> {
    let named: HashSet<&FileHash> = entries
        .iter()
        .flat_map(|entry| [&entry.epub.sha256, &entry.cover.sha256])
        .collect();
    let folder = layout.files_folder(out);
    let found = match fs::read_dir(&folder) {
        Ok(found) => found,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(stopped(&folder)(e)),
    };
    for file in found {
        let file = file.map_err(stopped(&folder))?;
        let hash = file.file_name().to_str().and_then(FileHash::new);
        if hash.is_some_and(|hash| !named.contains(&hash)) {
            let path = file.path();
            fs::remove_file(&path).map_err(stopped(&path))?;
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "build_tests.rs"]
mod tests;
