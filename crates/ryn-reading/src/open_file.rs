use ryn_text::text;
use std::collections::HashMap;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use parking_lot::Mutex;
use ryn_api::conversion::ConversionFailure;
use ryn_api::language_code::code_of_name;
use ryn_api::{
    ApiError, ApiResult, Backend, BookId, BookMatch, BookSearch, ComicBook, ErrorKind, FileContent,
    FileId, FileOpening, Format, LibraryId, MatchContext, OpenFile, ReaderBook, RenderChapter,
};
use ryn_formats::Protection;
use ryn_formats::comic::ZipPages;
use ryn_host::config::io_error;
use ryn_host::convert::Outcome;
use ryn_parse::clean::{clean_text, clean_value};
use ryn_reader::ReaderDoc;
use ryn_store::{BlobRef, StoreError};

use crate::ReadingHost;
use crate::comics::ComicTable;

/// The largest file that opens from the desktop: `MAX_BODY` of the server, the largest file that a
/// Mac can add.
pub const MAX_OPENED_FILE: u64 = 4 << 30;

const FOLDER: &str = "opened-files";

/// The copy has a folder of its own: its name comes from the user, and can be the name of a file of
/// the app (`reading.epub`, `images`).
const COPY_FOLDER: &str = "file";

/// The name of the file of the user can be long, so the temporary file does not take it.
const COPY_STEM: &str = "copy";

fn folder_name(id: FileId) -> String {
    format!("{}-{}", std::process::id(), id.0)
}

fn folder_process(name: &str) -> Option<u32> {
    let (pid, id) = name.split_once('-')?;
    if id.is_empty() || !id.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    pid.parse().ok()
}

fn remove_stopped(opened: &Path, own: bool) {
    let Ok(entries) = std::fs::read_dir(opened) else {
        return;
    };
    let mut changed = false;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let keep = match folder_process(&name) {
            Some(pid) if pid == std::process::id() => !own,
            Some(pid) => ryn_api::fs_temp::process_runs(pid),
            None => false,
        };
        if keep {
            continue;
        }
        let path = entry.path();
        let _ = if entry.file_type().is_ok_and(|t| t.is_dir()) {
            ryn_api::fs_retry::remove_dir_all(&path)
        } else {
            ryn_api::fs_retry::remove_file(&path)
        };
        changed = true;
    }
    if changed {
        ryn_api::fs_temp::sync_folder(opened);
    }
}

fn remove_folder(folder: &Path) {
    let _ = ryn_api::fs_retry::remove_dir_all(folder);
    if let Some(opened) = folder.parent() {
        ryn_api::fs_temp::sync_folder(opened);
    }
}

pub fn sweep_opened_files(cache_root: &Path) {
    let Ok(entries) = std::fs::read_dir(cache_root.join(FOLDER)) else {
        return;
    };
    for entry in entries.flatten() {
        if entry.file_type().is_ok_and(|t| t.is_dir()) {
            ryn_api::fs_temp::sweep(&entry.path());
            ryn_api::fs_temp::sweep(&entry.path().join(COPY_FOLDER));
        }
    }
}

pub(crate) fn copy_whole(reader: impl Read, copy: &Path) -> Result<(String, u64), StoreError> {
    let Some(folder) = copy.parent() else {
        // Not UI text: an error for developers: the copy is a file in a folder.
        return Err(StoreError::Invalid(format!(
            "{} is not a file in a folder",
            copy.display()
        )));
    };
    let temp = folder.join(ryn_api::fs_temp::temporary_name(COPY_STEM));
    let copied = ryn_store::copy_and_hash(reader, &temp).and_then(|done| {
        std::fs::OpenOptions::new()
            .write(true)
            .open(&temp)
            .and_then(|file| file.sync_all())
            .and_then(|()| ryn_api::fs_retry::rename(&temp, copy))
            .map_err(|e| StoreError::io(copy, e))?;
        Ok(done)
    });
    if copied.is_err() {
        let _ = std::fs::remove_file(&temp);
        return copied;
    }
    ryn_api::fs_temp::sync_folder_checked(folder).map_err(|e| StoreError::io(folder, e))?;
    copied
}

enum Reading {
    Book(Arc<Mutex<ReaderDoc>>, PathBuf),
    Comic {
        table: Arc<ComicTable>,
        archive: Arc<Mutex<ZipPages>>,
    },
}

struct Entry {
    blob: String,
    folder: PathBuf,
    reading: Reading,
}

#[derive(Default)]
pub(crate) struct OpenFiles {
    open: Mutex<HashMap<FileId, Arc<Entry>>>,
    next: AtomicU64,
}

pub fn name_of(path: &Path) -> String {
    match path.file_name() {
        Some(name) => {
            let name = name.to_string_lossy();
            clean_value(&name)
                .filter(|clean| clean != "." && clean != "..")
                .unwrap_or_else(|| name.into_owned())
        }
        None => clean_text(&path.display().to_string()),
    }
}

/// In bytes: a longer name does not fit ext4 or APFS, so the copy gets a cut name. Windows counts
/// UTF-16 units, as its file systems do for the name of the user.
const MAX_COPY_NAME: usize = if cfg!(windows) { usize::MAX } else { 255 };
/// In bytes, with the dot. A longer one is cut as a part of the name.
const MAX_COPY_EXTENSION: usize = 32;

fn copy_name(name: &str) -> String {
    let (stem, extension) = match name.rfind('.') {
        Some(dot) if name.len() - dot <= MAX_COPY_EXTENSION => name.split_at(dot),
        _ => (name, ""),
    };
    let end = stem.floor_char_boundary(MAX_COPY_NAME - extension.len());
    format!("{}{extension}", &stem[..end])
}

fn unreadable(name: &str) -> ApiError {
    ApiError::invalid(text!("core-open-unreadable", name = name))
}

fn not_opened(path: &Path, error: &ryn_formats::FormatError, name: &str) -> ApiError {
    crate::reader::format_fault(path, error)
        .map_or_else(|| unreadable(name), ryn_api::fault::Fault::error)
}

/// The path is untrusted. A symbolic link is the choice of the user and is followed; the check runs
/// on the open file.
fn open_regular(path: &Path) -> ApiResult<File> {
    let name = name_of(path);
    let file = ryn_formats::open_no_wait(path).map_err(|error| match error.kind() {
        std::io::ErrorKind::NotFound => {
            ApiError::not_found(text!("core-open-gone", name = name.as_str()))
        }
        std::io::ErrorKind::PermissionDenied => {
            ApiError::invalid(text!("core-open-no-access", name = name.as_str()))
        }
        _ => match ryn_api::fault::Fault::of_io(path, &error) {
            Some(fault) => fault.error(),
            None => {
                log::warn!("a file does not read: {}: {error}", path.display());
                ApiError::invalid(text!("core-open-cannot-read", name = name.as_str()))
            }
        },
    })?;
    let metadata = file.metadata().map_err(|e| io_error(path, e))?;
    if metadata.is_dir() {
        return Err(ApiError::invalid(text!(
            "core-open-folder",
            name = name.as_str()
        )));
    }
    if !metadata.is_file() {
        return Err(ApiError::invalid(text!(
            "core-open-not-a-book",
            name = name.as_str()
        )));
    }
    if metadata.len() > MAX_OPENED_FILE {
        return Err(too_large(&name));
    }
    Ok(file)
}

fn too_large(name: &str) -> ApiError {
    ApiError::invalid(text!(
        "core-open-too-large",
        name = name,
        size = MAX_OPENED_FILE >> 30
    ))
}

fn read_last(libraries: &dyn Backend, holders: Vec<(LibraryId, BookId)>) -> Option<FileOpening> {
    let mut best: Option<(i64, LibraryId, BookId)> = None;
    let mut first = None;
    for (library, book) in holders {
        first.get_or_insert_with(|| (library.clone(), book));
        let read = libraries
            .book(&library, book)
            .ok()
            .and_then(|detail| detail.row.last_read);
        if let Some(read) = read
            && best.as_ref().is_none_or(|(time, ..)| read.0 > *time)
        {
            best = Some((read.0, library, book));
        }
    }
    best.map(|(_, library, book)| (library, book))
        .or(first)
        .map(|(library, book)| FileOpening::InLibrary { library, book })
}

/// After a network error the other libraries wait for the same timeout, so the search ends.
fn holder(
    libraries: &dyn Backend,
    blob: &BlobRef,
    current: Option<&LibraryId>,
) -> Option<FileOpening> {
    let name = blob.file_name();
    let list = libraries.libraries().unwrap_or_default();
    let mut holders = Vec::new();
    let current_first = list.iter().filter(|l| Some(&l.id) == current);
    let others = list.iter().filter(|l| Some(&l.id) != current);
    for library in current_first.chain(others) {
        match libraries.book_with_file(&library.id, &name) {
            Ok(Some(book)) if Some(&library.id) == current => {
                return Some(FileOpening::InLibrary {
                    library: library.id.clone(),
                    book,
                });
            }
            Ok(Some(book)) => holders.push((library.id.clone(), book)),
            Ok(None) => {}
            Err(error) if error.kind == ErrorKind::Network => break,
            Err(_) => {}
        }
    }
    read_last(libraries, holders)
}

fn title_of(title: Option<String>, name: &str) -> String {
    title
        .filter(|title| !title.trim().is_empty())
        .unwrap_or_else(|| {
            Path::new(name)
                .file_stem()
                .and_then(|stem| clean_value(&stem.to_string_lossy()))
                .unwrap_or_else(|| name.to_owned())
        })
}

fn contained<T>(f: impl FnOnce() -> Option<T>) -> Option<T> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f))
        .ok()
        .flatten()
}

fn epub_to_read(
    outcome: ApiResult<Outcome>,
    copy: &Path,
    format: Format,
    folder: &Path,
    name: &str,
) -> ApiResult<PathBuf> {
    match outcome {
        Ok(Outcome::NotNeeded) => Ok(copy.to_owned()),
        Ok(Outcome::Converted { epub: bytes, .. }) => {
            let epub = folder.join("reading.epub");
            ryn_api::fs_temp::replace(&epub, &bytes).map_err(|e| io_error(&epub, e))?;
            Ok(epub)
        }
        _ if format == Format::Epub => Ok(copy.to_owned()),
        Ok(Outcome::Failed(reason) | Outcome::Damaged(reason)) => {
            let protection = if reason == ConversionFailure::Drm {
                Some(Protection::Drm)
            } else {
                contained(|| ryn_formats::protection(copy, format).ok()).flatten()
            };
            Err(match protection {
                Some(Protection::Drm) => {
                    ApiError::invalid(text!("core-open-protected", name = name))
                }
                Some(Protection::Password) => {
                    ApiError::invalid(text!("core-open-needs-password", name = name))
                }
                None => unreadable(name),
            })
        }
        Err(fault) => Err(fault),
    }
}

fn open_book(
    copy: &Path,
    format: Format,
    folder: &Path,
    name: &str,
) -> ApiResult<(ReaderDoc, ReaderBook, PathBuf)> {
    let outcome = contained(|| Some(ryn_host::convert::convert_stored(copy)))
        .unwrap_or(Ok(Outcome::Failed(ConversionFailure::ConverterFailed)));
    let epub = epub_to_read(outcome, copy, format, folder, name)?;
    let doc = match contained(|| Some(ReaderDoc::open(&epub, &folder.join("images")))) {
        Some(Ok(doc)) => doc,
        Some(Err(error)) => return Err(not_opened(&epub, &error, name)),
        None => return Err(unreadable(name)),
    };
    if doc.chapters().is_empty() {
        return Err(unreadable(name));
    }
    let metadata = contained(|| ryn_formats::read_metadata(copy, format).ok());
    let (title, language) = metadata.map_or((None, None), |metadata| {
        let language = metadata.languages.into_iter().next();
        let language = language.map(|l| code_of_name(&l).map_or(l, str::to_owned));
        (metadata.title, language)
    });
    let book = ReaderBook {
        opened_from_device: None,
        book: BookId(0),
        title: title_of(title, name),
        chapters: doc.chapters().to_vec(),
        chapter_lengths: doc.chapter_lengths(),
        toc: doc.toc().to_vec(),
        position: None,
        language,
        bookmarks: Vec::new(),
    };
    Ok((doc, book, epub))
}

fn open_comic(
    copy: &Path,
    format: Format,
    hash: &str,
    folder: &Path,
    name: &str,
) -> ApiResult<(ComicTable, ZipPages, ComicBook)> {
    let scan = contained(|| Some(ryn_formats::comic::scan(copy, format)))
        .ok_or_else(|| unreadable(name))?
        .map_err(|error| not_opened(copy, &error, name))?;
    if scan.pages.is_empty() {
        return Err(unreadable(name));
    }
    let metadata = ryn_formats::comic::metadata(&scan);
    let cbz = crate::comics::cbz_in(folder, hash, copy, format).map_err(|error| {
        if ryn_api::fault::is_file_fault(&error.message) {
            error
        } else {
            unreadable(name)
        }
    })?;
    let archive = ZipPages::open(&cbz).map_err(|error| not_opened(&cbz, &error, name))?;
    let table = ComicTable::of(&scan);
    let book = ComicBook {
        book: BookId(0),
        title: title_of(metadata.title, name),
        pages: table.pages.clone(),
        direction: table.direction,
        position: None,
        series: None,
        bookmarks: Vec::new(),
    };
    Ok((table, archive, book))
}

impl dyn ReadingHost + '_ {
    /// The app calls it at its start, before it opens a file: it removes the folders of this
    /// process too.
    pub fn clear_opened_files(&self) {
        remove_stopped(&self.paths().cache_root.join(FOLDER), true);
    }

    pub fn open_file_in(
        &self,
        libraries: &dyn Backend,
        path: &Path,
        current: Option<&LibraryId>,
    ) -> ApiResult<FileOpening> {
        self.sandbox_open(path);
        let source = open_regular(path);
        self.sandbox_forget(path);
        let source = source?;
        let id = FileId(
            self.reading_fields()
                .files
                .next
                .fetch_add(1, Ordering::SeqCst)
                + 1,
        );
        let opened = self.paths().cache_root.join(FOLDER);
        // The start of the app can fail to remove them, so each open tries again.
        remove_stopped(&opened, false);
        let folder = opened.join(folder_name(id));
        // A folder of an earlier process with the same ID: its files are not of this open.
        if folder.exists() {
            remove_folder(&folder);
        }
        let copy_folder = folder.join(COPY_FOLDER);
        std::fs::create_dir_all(&copy_folder).map_err(|e| io_error(&copy_folder, e))?;
        let opening = self.take_in(libraries, path, source, id, &folder, current);
        if !matches!(opening, Ok(FileOpening::Outside(_))) {
            remove_folder(&folder);
        }
        opening
    }

    fn take_in(
        &self,
        libraries: &dyn Backend,
        path: &Path,
        source: File,
        id: FileId,
        folder: &Path,
        current: Option<&LibraryId>,
    ) -> ApiResult<FileOpening> {
        let name = name_of(path);
        let copy = folder.join(COPY_FOLDER).join(copy_name(&name));
        let (hash, length) =
            copy_whole(source.take(MAX_OPENED_FILE + 1), &copy).map_err(|error| {
                match error.fault() {
                    Some(fault) => fault.error(),
                    None => {
                        log::warn!("a file does not read: {}: {error}", copy.display());
                        ApiError::invalid(text!("core-open-cannot-read", name = name.as_str()))
                    }
                }
            })?;
        if length > MAX_OPENED_FILE {
            return Err(too_large(&name));
        }
        let format = ryn_formats::detect_format_checked(&copy)
            .map_err(|e| io_error(&copy, e))?
            .ok_or_else(|| {
                ApiError::invalid(text!("core-open-not-a-book", name = name.as_str()))
            })?;
        let blob = BlobRef {
            hash: hash.clone(),
            extension: format.extension().to_owned(),
        };
        if let Some(opening) = holder(libraries, &blob, current) {
            return Ok(opening);
        }
        let blob = blob.file_name();
        if let Some((same, _)) = self
            .reading_fields()
            .files
            .open
            .lock()
            .iter()
            .find(|(_, entry)| entry.blob == blob)
        {
            return Ok(FileOpening::AlreadyOpen(*same));
        }
        let (reading, content) = if format.is_comic() {
            let (table, archive, comic) = open_comic(&copy, format, &hash, folder, &name)?;
            let reading = Reading::Comic {
                table: Arc::new(table),
                archive: Arc::new(Mutex::new(archive)),
            };
            (reading, FileContent::Comic(comic))
        } else {
            let (doc, book, epub) = open_book(&copy, format, folder, &name)?;
            (
                Reading::Book(Arc::new(Mutex::new(doc)), epub),
                FileContent::Book(book),
            )
        };
        self.reading_fields().files.open.lock().insert(
            id,
            Arc::new(Entry {
                blob,
                folder: folder.to_owned(),
                reading,
            }),
        );
        Ok(FileOpening::Outside(Box::new(OpenFile {
            id,
            copy,
            content,
        })))
    }

    fn open_entry(&self, file: FileId) -> ApiResult<Arc<Entry>> {
        self.reading_fields()
            .files
            .open
            .lock()
            .get(&file)
            .cloned()
            // Not UI text: an error for developers: the reader names only an open file.
            .ok_or_else(|| ApiError::not_found("the file is not open"))
    }

    pub fn open_file_epub(&self, file: FileId) -> Option<PathBuf> {
        match &self.open_entry(file).ok()?.reading {
            Reading::Book(_, epub) => Some(epub.clone()),
            Reading::Comic { .. } => None,
        }
    }

    pub fn open_doc_of(&self, file: FileId) -> ApiResult<Arc<Mutex<ReaderDoc>>> {
        match &self.open_entry(file)?.reading {
            Reading::Book(doc, _) => Ok(doc.clone()),
            // Not UI text: an error for developers: the app reads a comic as a comic.
            Reading::Comic { .. } => Err(ApiError::invalid("the file is a comic")),
        }
    }

    pub fn file_chapter_of(&self, file: FileId, index: u32) -> ApiResult<RenderChapter> {
        let doc = self.open_doc_of(file)?;
        let doc = doc.lock();
        if index as usize >= doc.chapters().len() {
            return Err(ApiError::not_found(format!(
                // Not UI text: an error for developers: the reader asks only for a chapter of the book.
                "the book has no chapter {index}"
            )));
        }
        crate::reader::reader_step(|| {
            doc.chapter(index as usize)
                .map_err(|e| crate::reader::format_error(doc.file(), e))
        })
    }

    pub fn file_page_of(&self, file: FileId, index: u32) -> ApiResult<PathBuf> {
        let entry = self.open_entry(file)?;
        let Reading::Comic { table, archive } = &entry.reading else {
            // Not UI text: an error for developers: the app reads a comic as a comic.
            return Err(ApiError::invalid("the file is not a comic"));
        };
        crate::comics::extract_page(table, archive, &entry.folder.join("pages"), index)
    }

    pub fn search_file_of(&self, file: FileId, query: &str) -> ApiResult<BookSearch> {
        let doc = self.open_doc_of(file)?;
        let doc = doc.lock();
        Ok(crate::search::search_doc(&doc, query))
    }

    pub fn file_contexts_of(
        &self,
        file: FileId,
        matches: &[BookMatch],
    ) -> ApiResult<Vec<MatchContext>> {
        let doc = self.open_doc_of(file)?;
        let doc = doc.lock();
        crate::search::contexts_in_doc(&doc, matches)
    }

    pub fn close_file_of(&self, file: FileId) {
        let entry = self.reading_fields().files.open.lock().remove(&file);
        if let Some(entry) = entry {
            remove_folder(&entry.folder);
        }
    }
}

#[cfg(any(test, feature = "test-support"))]
pub mod doors {
    pub const FOLDER: &str = super::FOLDER;
}

#[cfg(test)]
#[path = "open_file_faults_tests.rs"]
mod faults_tests;

#[cfg(test)]
#[path = "open_file_clean_text_tests.rs"]
mod clean_text_tests;
