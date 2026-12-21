//! A book file from the desktop.
//!
//! A double click on a file gives its path. The core copies the file into the cache
//! folder and hashes it in one read. If a library has those exact bytes, the reader opens
//! that book. Else the file stays open here, outside every library: the reader reads it
//! through `file_chapter_of` and the calls next to it. Nothing here touches a
//! store, so no record, no blob, and no reading data comes from such a file.
//!
//! The files of such a book are in `<cache root>/opened-files/<pid>-<id>/`:
//!
//! - The copy and `reading.epub` go through a temporary file of the process, which is synced
//!   and renamed over the file (`copy_whole`, `ryn_api::fs_temp::replace`): a file of the
//!   folder is whole or missing, and a file that is already there is replaced.
//! - `Backend::close_file` removes the folder when the reader closes, and syncs
//!   `opened-files/`, so that a power loss does not bring the copies back. A folder that is
//!   already gone is no error. If the user adds the file to a library, the copy stays until
//!   its reader closes, because a chapter that the reader asked for before the add still
//!   reads from it.
//! - The app removes the folders of `opened-files/` at each start (`Core::clear_opened_files`),
//!   because a quit or a crash can leave a copy. It keeps the folders of another process that
//!   runs, because a second copy of the app reads from them. Each open removes the folders of
//!   each process that no longer runs too, so a start that could not remove them does not
//!   leave them. The start of the core removes the temporary files that a stopped process
//!   left in the folders (`sweep_opened_files`). The background server never calls
//!   `Core::clear_opened_files`.

use ryn_text::text;
use std::collections::HashMap;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use parking_lot::Mutex;
use ryn_api::{
    ApiError, ApiResult, Backend, BookId, BookMatch, BookSearch, ComicBook, ErrorKind, FileContent,
    FileId, FileOpening, Format, LibraryId, MatchContext, OpenFile, ReaderBook, RenderChapter,
};
use ryn_formats::comic::ZipPages;
use ryn_host::config::io_error;
use ryn_parse::clean::{clean_text, clean_value};
use ryn_reader::ReaderDoc;
use ryn_store::{BlobRef, StoreError};

use crate::ReadingHost;
use crate::comics::ComicTable;

/// The largest file that opens from the desktop, in bytes: `MAX_BODY` of the server, the
/// largest file that a Mac can add (`docs/security.md`, "Files from outside").
pub const MAX_OPENED_FILE: u64 = 4 << 30;

/// The folder of the cache root that holds the open files, one folder each.
const FOLDER: &str = "opened-files";

/// The stem of the name of the temporary file of a copy ([`copy_whole`]). The name of the
/// file of the user can be long: the temporary file does not take it.
const COPY_STEM: &str = "copy";

/// The name of the folder of the open file `id` of this process: `<pid>-<id>`. The ID of the
/// process keeps the folders of two copies of the app apart (each copy counts its files
/// from 1), and the start removes only the folders of a process that no longer runs
/// ([`remove_stopped`]).
fn folder_name(id: FileId) -> String {
    format!("{}-{}", std::process::id(), id.0)
}

/// The process that made the folder `name` of `opened-files/` ([`folder_name`]). `None` for
/// another name.
fn folder_process(name: &str) -> Option<u32> {
    let (pid, id) = name.split_once('-')?;
    if id.is_empty() || !id.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    pid.parse().ok()
}

/// Removes the folders in `opened` (the folder `opened-files/`) of each process that no
/// longer runs, and the entries whose name names no process. If `own` is true, the folders
/// of this process go too. The folders of another process that runs stay: a second copy of
/// the app reads its files from them. Then `opened` syncs, so that a power loss does not
/// bring the copies back. The copies are a cache: an error leaves a folder, and the next
/// start or open tries again.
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

/// Removes the folder `folder` of an open file, then syncs its parent folder, so that a
/// power loss does not bring the copies back. A folder that is already gone (a second copy
/// of the app or the user removed it) is no error: the copies are a cache.
fn remove_folder(folder: &Path) {
    let _ = ryn_api::fs_retry::remove_dir_all(folder);
    if let Some(opened) = folder.parent() {
        ryn_api::fs_temp::sync_folder(opened);
    }
}

/// Removes the temporary files that a stopped process left in the folders of the open
/// files under `cache_root` (`ryn_api::fs_temp::sweep`): a copy or a converted EPUB whose
/// write a kill or a power loss stopped. The copies themselves stay: only the start of the
/// app removes them (`Core::clear_opened_files`). The core calls it at its start.
pub fn sweep_opened_files(cache_root: &Path) {
    let Ok(entries) = std::fs::read_dir(cache_root.join(FOLDER)) else {
        return;
    };
    for entry in entries.flatten() {
        if entry.file_type().is_ok_and(|t| t.is_dir()) {
            ryn_api::fs_temp::sweep(&entry.path());
        }
    }
}

/// Copies `reader` to the file `copy`, and gives the hash and the length of the bytes
/// (`ryn_store::copy_and_hash`). The bytes go to a temporary file of this process beside
/// `copy` (`ryn_api::fs_temp::temporary_name`). The temporary file syncs and is renamed over
/// `copy`, then the folder syncs. So `copy` is the whole file or missing, never a part of a
/// file, and a file that is already at `copy` is replaced. On an error the temporary file
/// goes, and a file at `copy` stays as it was. If the process stops, the next start removes
/// the temporary file ([`sweep_opened_files`]).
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
    // The rename reaches the disk with the folder.
    ryn_api::fs_temp::sync_folder_checked(folder).map_err(|e| StoreError::io(folder, e))?;
    copied
}

/// The bytes that a file outside every library keeps open.
enum Reading {
    /// The book and the path of the EPUB that it reads: the file, or its converted EPUB 3.
    Book(Arc<Mutex<ReaderDoc>>, PathBuf),
    Comic {
        table: Arc<ComicTable>,
        archive: Arc<Mutex<ZipPages>>,
    },
}

struct Entry {
    /// The blob name that the file would have in a library.
    blob: String,
    /// The folder with the copy of the file and everything made from it.
    folder: PathBuf,
    reading: Reading,
}

/// The files that are open outside the libraries: normally one, and two while the next
/// file opens and the reader still shows the one before it.
#[derive(Default)]
pub(crate) struct OpenFiles {
    open: Mutex<HashMap<FileId, Arc<Entry>>>,
    next: AtomicU64,
}

/// The name of the file at `path`, under the clean text rule (`docs/security.md`, "Clean
/// text"): the reader shows it, a message names it, and the copy keeps it. A name that
/// the rule leaves empty, `.`, or `..` keeps its characters: the copy needs a name of its
/// own folder.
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

/// The sentence for a file that does not read: a damaged file, or a file of another kind.
/// The reason of the parser names its inner parts, and it does not help the reader.
fn unreadable(name: &str) -> ApiError {
    ApiError::invalid(text!("core-open-unreadable", name = name))
}

/// Opens the file at `path`, and refuses every path that is no regular file of a size
/// that the app reads. The system gave the path, so it is untrusted: a symbolic link is
/// the choice of the user and is followed, a named pipe must not stop the read, and the
/// check runs on the open file (`docs/security.md`, "Files from outside").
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

/// The library of `holders` that opens: the one where the reader read the book last. Of
/// the libraries without a last-read time, the first of the list. `current` was checked
/// before: it would win.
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

/// The library that has the file `blob`, as the rules of the table of the reader say. The libraries
/// are those that `libraries` shows: the libraries of the Mac in the window. A library that does
/// not answer (a disk that is gone) counts as a library without the file. After a network error the
/// others wait for the same timeout, so the search ends.
fn holder(
    libraries: &dyn Backend,
    blob: &BlobRef,
    current: Option<&LibraryId>,
) -> Option<FileOpening> {
    let name = blob.file_name();
    let list = libraries.libraries().unwrap_or_default();
    let mut holders = Vec::new();
    // The current library first: it wins, and the other libraries need no check.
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

/// The title of a file: from the book, else the name of the file without its extension.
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

/// Runs a parser on untrusted bytes: a panic fails this file only.
fn contained<T>(f: impl FnOnce() -> Option<T>) -> Option<T> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f))
        .ok()
        .flatten()
}

/// Opens a book for the reader: the EPUB 3 itself, else the converted EPUB 3 in `folder`,
/// as a book of a library reads. An EPUB that does not convert still reads as it is.
fn open_book(
    copy: &Path,
    format: Format,
    folder: &Path,
    name: &str,
) -> ApiResult<(ReaderDoc, ReaderBook, PathBuf)> {
    use ryn_host::convert::Outcome;
    let outcome = contained(|| Some(ryn_host::convert::convert(copy))).unwrap_or(Outcome::Failed(
        ryn_api::conversion::ConversionFailure::ConverterFailed,
    ));
    let epub = match outcome {
        Outcome::NotNeeded => copy.to_owned(),
        Outcome::Converted { epub: bytes, .. } => {
            let epub = folder.join("reading.epub");
            // A temporary file renamed over the file: the file is whole or missing.
            ryn_api::fs_temp::replace(&epub, &bytes).map_err(|e| io_error(&epub, e))?;
            epub
        }
        Outcome::Failed(_) | Outcome::Damaged(_) if format == Format::Epub => copy.to_owned(),
        Outcome::Failed(_) | Outcome::Damaged(_) => return Err(unreadable(name)),
    };
    let doc = match contained(|| Some(ReaderDoc::open(&epub, &folder.join("images")))) {
        Some(Ok(doc)) => doc,
        // A fault of the disk is not a damaged book.
        Some(Err(error)) => {
            return Err(crate::reader::format_fault(&epub, &error)
                .map_or_else(|| unreadable(name), ryn_api::fault::Fault::error));
        }
        None => return Err(unreadable(name)),
    };
    if doc.chapters().is_empty() {
        return Err(unreadable(name));
    }
    let metadata = contained(|| ryn_formats::read_metadata(copy, format).ok());
    let (title, language) = metadata.map_or((None, None), |metadata| {
        (metadata.title, metadata.languages.first().cloned())
    });
    let book = ReaderBook {
        opened_from_device: None,
        // The book has no ID: nothing reads this one.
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

/// Opens a comic for the page reader. The reading copy of a CB7 or a CBT goes to `folder`.
fn open_comic(
    copy: &Path,
    format: Format,
    hash: &str,
    folder: &Path,
    name: &str,
) -> ApiResult<(ComicTable, ZipPages, ComicBook)> {
    let scan = contained(|| ryn_formats::comic::scan(copy, format).ok())
        .ok_or_else(|| unreadable(name))?;
    if scan.pages.is_empty() {
        return Err(unreadable(name));
    }
    let metadata = ryn_formats::comic::metadata(&scan);
    let cbz = crate::comics::cbz_in(folder, hash, copy, format).map_err(|_| unreadable(name))?;
    let archive = ZipPages::open(&cbz).map_err(|_| unreadable(name))?;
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
    /// Removes the open files of an earlier run. The app calls it at its start, before it
    /// opens a file, because a quit or a crash can leave a copy behind. It removes the
    /// folders of this process and of each process that no longer runs, and keeps the
    /// folders of another process that runs: a second copy of the app reads from them. The
    /// background server does not call it: it shares the cache folder with an app that
    /// reads.
    pub fn clear_opened_files(&self) {
        remove_stopped(&self.paths().cache_root.join(FOLDER), true);
    }

    /// [`ryn_api::calls::ReaderCalls::open_file`]. `libraries` answers which library has
    /// the file: this core, or the client, which asks the Mac in the window.
    pub fn open_file_in(
        &self,
        libraries: &dyn Backend,
        path: &Path,
        current: Option<&LibraryId>,
    ) -> ApiResult<FileOpening> {
        // In the App Sandbox, the system gives the app the file; the background server
        // that got it leaves a bookmark.
        self.sandbox_open(path);
        let source = open_regular(path);
        // The app reads the file once: the bookmark has done its work.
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
        // The copies of a process that stopped go here too: the start of the app can fail
        // to remove them (a read error of the folder), and the background server never
        // calls it. The folders of this process and of a second copy of the app stay.
        remove_stopped(&opened, false);
        let folder = opened.join(folder_name(id));
        // A folder of an earlier process with the same ID: its files are not of this open.
        if folder.exists() {
            remove_folder(&folder);
        }
        // The cache is made again when it is gone: its files are copies.
        std::fs::create_dir_all(&folder).map_err(|e| io_error(&folder, e))?;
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
        // The copy keeps the name of the file. A file that grows past the limit while it
        // is read stops one byte after it. The copy is whole or missing.
        let copy = folder.join(&name);
        let (hash, length) =
            copy_whole(source.take(MAX_OPENED_FILE + 1), &copy).map_err(|error| {
                match error.fault() {
                    // A fault of the disk is not a file that does not read.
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
        // A file of no format that the app reads, for example a Palm database of another
        // reader, is no book file; a damaged book of a known format fails later.
        let format = ryn_formats::detect_format(&copy).ok_or_else(|| {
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

    /// The path of the EPUB that the reader reads for the open file `file`. `None` for a
    /// comic, and for a file that is not open.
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
        doc.chapter(index as usize)
            .map_err(|error| ApiError::other(error.to_string()))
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

    /// Closes the open file `file`: its folder goes, and the removal is durable
    /// (`remove_folder`). A folder that is already gone is no error.
    pub fn close_file_of(&self, file: FileId) {
        let entry = self.reading_fields().files.open.lock().remove(&file);
        if let Some(entry) = entry {
            remove_folder(&entry.folder);
        }
    }
}

/// The private names of this module that the tests of `ryn-core` use.
#[cfg(any(test, feature = "test-support"))]
pub mod doors {
    /// The folder of the copies of the open files, in the cache folder.
    pub const FOLDER: &str = super::FOLDER;
}

#[cfg(test)]
#[path = "open_file_faults_tests.rs"]
mod faults_tests;

#[cfg(test)]
#[path = "open_file_clean_text_tests.rs"]
mod clean_text_tests;
