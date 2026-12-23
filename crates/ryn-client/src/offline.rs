//! Books available offline, and the changes that wait for the server of another Mac.
//!
//! While the app shows the libraries of another Mac, this Mac keeps:
//!
//! - the last lists of libraries and books and the details of the books it showed, so
//!   the library still shows while the other Mac cannot be reached;
//! - a copy of each book that the user marks "Available offline", and of the book that
//!   is open in the reader, so it still opens and reads;
//! - the changes made while the other Mac cannot be reached (reading position,
//!   progress, status, highlights, notes, My Words), in order. They go to the other
//!   Mac when it can be reached again.
//!
//! Everything lives under `Offline/<server id>/` in the app folder. A kept book is in
//! `Offline/<server_id>/<library>/books/<book>/`: its EPUB, its details, and its last
//! position, and it opens from there. The changes go to `Offline/<server_id>/queue.jsonl`:
//! the reading position, progress, status, highlights, notes, bookmarks, and saved words.
//! A queued change of a highlight names only the fields that the user changed
//! (`HighlightChange`), as the call `update_highlight` does.
//!
//! The app and `readwyn-cli` use the same files at the same time, each with an [`Offline`]
//! of its own. Two lock files beside the queue keep its changes: `queue.lock` for each read,
//! append, and rewrite of `queue.jsonl`, and `flush.lock` for a whole flush.

use ryn_text::text;
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use parking_lot::{Mutex, MutexGuard};
pub use ryn_api::Queued;
use ryn_api::fault::Fault;
use ryn_api::queue::{add_highlight, apply_change};
use ryn_api::{
    Annotation, AnnotationKind, ApiError, ApiResult, Backend, BookDetail, BookId, BookKind,
    BookMatch, BookQuery, BookRow, BookSearch, Bookmark, ErrorKind, Filter, HighlightChange,
    LibraryId, LibraryInfo, MatchContext, NewHighlight, OfflineBooks, PendingChanges, ReaderBook,
    ReadingPosition, ReadingStatus, RenderChapter, SOURCE_MAC, SortKey, Timestamp, word_key,
};
use ryn_reader::ReaderDoc;
use ryn_store::cache::{search_fold, sort_title};
use serde::{Deserialize, Serialize};

/// How many sent changes may wait in the queue file before the flush removes them.
const BATCH: usize = 64;

/// The mark of a line of the queue: a unique ID, next to the fields of the change.
#[derive(Deserialize)]
struct Mark {
    n: String,
}

/// Sends one queued change with the mark of its line (empty for a line without a mark),
/// with the highlight IDs mapped by its third argument, and gives the server's ID of a
/// new highlight.
type Sender<'a> = dyn Fn(&Queued, &str, &dyn Fn(&str) -> String) -> ApiResult<Option<String>> + 'a;

/// The reader of a book that this Mac opened from its own copy.
struct OpenCopy {
    library: LibraryId,
    book: BookId,
    doc: ReaderDoc,
    /// The kept copy of the book file, for the message of a read that fails.
    file: PathBuf,
    /// The content hash of the EPUB, for the anchors of new highlights.
    hash: String,
    group: Vec<String>,
    annotations: Vec<Annotation>,
}

/// How a book opened on the server: it opens there again in the same way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpenReading {
    pub comic: bool,
    pub private: bool,
}

pub struct Offline {
    root: PathBuf,
    server: Mutex<Option<PathBuf>>,
    open: Mutex<Option<OpenCopy>>,
    /// Held while the queue file is read or changes, with `queue.lock` for the other
    /// processes ([`Offline::hold_queue`]).
    queue: Mutex<()>,
    /// Held for a whole flush, with `flush.lock` for the other processes
    /// ([`Offline::hold_flush`]).
    flushing: Mutex<()>,
    /// Held while a change goes into the kept details of a book.
    details: Mutex<()>,
    /// Counts of file writes, for the tests of the cost of the queue.
    writes: Writes,
    /// The books whose reading on the server a queued [`Queued::Close`] ends, until
    /// they open on the server again.
    closed: Mutex<HashSet<(LibraryId, BookId)>>,
    /// The books whose reader shows them from the server now.
    reading: Mutex<HashMap<(LibraryId, BookId), OpenReading>>,
    /// The books whose reading a flush ended on the server while their reader stayed
    /// open: the reading starts there again when nothing waits.
    reopen: Mutex<HashSet<(LibraryId, BookId)>>,
    /// A change that the client sent online with a mark and whose answer was lost: it
    /// joins the queue with that mark ([`Offline::queue_lost`]).
    lost: Mutex<Option<(Queued, String)>>,
    /// The changes that the server refused for good, in the order of the flushes, until
    /// [`Offline::flush`] or [`Offline::take_refused`] takes them. They wait here, not in
    /// the result of one flush: a flush that stops with an error loses none of them.
    refused: Mutex<Vec<Queued>>,
}

/// A lock of the queue for the threads of this process and for the other processes. Both
/// go when the value drops.
struct QueueLock<'a> {
    // `None` if there is no lock (`ryn_api::fs_temp::hold_lock`): the step goes on with the
    // lock of this process only.
    _file: Option<fs::File>,
    _threads: MutexGuard<'a, ()>,
}

#[derive(Default)]
struct Writes {
    /// Rewrites of `queue.jsonl`.
    queue: std::sync::atomic::AtomicUsize,
    /// Writes of `rows.json`.
    rows: std::sync::atomic::AtomicUsize,
}

impl Writes {
    fn count(counter: &std::sync::atomic::AtomicUsize) {
        counter.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
}

/// The error of an offline file: the message of a fault of the computer, else the path and
/// the error (`ryn_api::fault::io_error`).
fn io(path: &Path, error: std::io::Error) -> ApiError {
    ryn_api::fault::io_error(path, &error)
}

/// The folders of the server folder `dir` that can hold temporary files: the folder, each
/// library folder, its `details`, and each book folder. The images of a kept book are not
/// temporary files.
fn temp_folders(dir: &Path) -> Vec<PathBuf> {
    let mut folders = vec![dir.to_owned()];
    for library in subfolders(dir) {
        folders.push(library.join("details"));
        folders.extend(subfolders(&library.join("books")));
        folders.push(library);
    }
    folders
}

/// The number of folders of `dir` below the app folder `app_folder`: the folders that a
/// write of the offline files can make. A `dir` outside the app folder gets none. Without an
/// app folder (a root of the offline files without a folder above it), every folder of
/// `dir` counts.
fn folders_below(app_folder: Option<&Path>, dir: &Path) -> usize {
    match app_folder {
        Some(app) => dir
            .strip_prefix(app)
            .map_or(0, |rest| rest.components().count()),
        None => dir.components().count(),
    }
}

fn subfolders(dir: &Path) -> Vec<PathBuf> {
    fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|t| t.is_dir()))
        .map(|entry| entry.path())
        .collect()
}

/// Appends `lines` (whole lines, each with its `\n`) to the queue file `file`, with one
/// write. A write that was cut off earlier (a full disk, a power loss) can leave a line
/// without its `\n`: a `\n` then goes first, so the cut line never takes the new lines
/// with it. A failed write removes the bytes that it wrote, so the file ends as before. The
/// flush drops the cut line. A read of the queue takes a part of a line, also one cut in the
/// middle of a character, as a line that does not parse: it hides no other change.
fn append_lines(file: &Path, mut lines: Vec<u8>) -> std::io::Result<()> {
    use std::io::{Read, Seek, SeekFrom};
    // Not `append`: on Windows, `set_len` fails on a file opened to append.
    let mut f = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(file)?;
    let start = f.seek(SeekFrom::End(0))?;
    if start > 0 {
        let mut last = [0u8; 1];
        f.seek(SeekFrom::End(-1))?;
        f.read_exact(&mut last)?;
        if last[0] != b'\n' {
            lines.insert(0, b'\n');
        }
        f.seek(SeekFrom::End(0))?;
    }
    let written = f.write_all(&lines).and_then(|()| f.sync_data());
    if written.is_err() {
        let _ = f.set_len(start).and_then(|()| f.sync_data());
    }
    written
}

fn read_json<T: for<'de> Deserialize<'de>>(path: &Path) -> Option<T> {
    serde_json::from_slice(&fs::read(path).ok()?).ok()
}

fn safe(id: &str) -> String {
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

impl Offline {
    pub fn new(root: PathBuf) -> Offline {
        Offline {
            root,
            server: Mutex::new(None),
            open: Mutex::new(None),
            queue: Mutex::new(()),
            flushing: Mutex::new(()),
            details: Mutex::new(()),
            writes: Writes::default(),
            closed: Mutex::new(HashSet::new()),
            reading: Mutex::new(HashMap::new()),
            reopen: Mutex::new(HashSet::new()),
            lost: Mutex::new(None),
            refused: Mutex::new(Vec::new()),
        }
    }

    /// The server whose copies this Mac uses: `None` for the server of this Mac. The
    /// temporary files that a stopped process left in the folders of the server go
    /// (`ryn_api::fs_temp::sweep`): the folder of the server, each library folder, its
    /// `details`, and each book folder (`temp_folders`).
    pub fn set_server(&self, server: Option<&str>) {
        let dir = server.map(|s| self.root.join(safe(s)));
        if let Some(dir) = &dir {
            for folder in temp_folders(dir) {
                ryn_api::fs_temp::sweep(&folder);
            }
        }
        *self.server.lock() = dir;
        *self.open.lock() = None;
    }

    /// Removes the temporary files that a stopped process left in the folders of every
    /// server (`ryn_api::fs_temp::sweep`), also of a server that the app does not show now.
    /// The start of the client calls it.
    pub fn sweep_all(&self) {
        for dir in subfolders(&self.root) {
            for folder in temp_folders(&dir) {
                ryn_api::fs_temp::sweep(&folder);
            }
        }
    }

    /// True if the app folder that holds the root of the offline files is gone: a disk
    /// that left, or a folder that the user moved.
    fn app_folder_gone(&self) -> bool {
        self.root
            .parent()
            .is_some_and(|app_folder| !app_folder.as_os_str().is_empty() && !app_folder.is_dir())
    }

    /// Makes the folder `dir` under the root of the offline files: only the folders below
    /// the app folder (`Offline/`, the folder of the server, and the folders under it,
    /// `ryn_api::fs_temp::make_folders`). The app folder that holds the root is never made
    /// again: if it is gone (a disk that left, a folder that the user moved), also while
    /// this call makes the folders, the write fails with `fault-folder-gone` and the data
    /// does not split.
    fn make_folder(&self, dir: &Path) -> ApiResult<()> {
        if self.app_folder_gone() {
            return Err(Fault::FolderGone.error());
        }
        let app_folder = self.root.parent().filter(|app| !app.as_os_str().is_empty());
        let levels = folders_below(app_folder, dir);
        ryn_api::fs_temp::make_folders(dir, levels).map_err(|error| {
            // A folder above the folders of the offline files is missing: the app folder
            // went away.
            if error.kind() == std::io::ErrorKind::NotFound {
                Fault::FolderGone.error()
            } else {
                io(dir, error)
            }
        })
    }

    /// Writes `value` as JSON to `path` in one step. A file that holds the same JSON
    /// already is not written again: the copy for the reader writes the same details at
    /// each open, and a write that the end of the process cuts leaves a temporary file.
    fn write_json(&self, path: &Path, value: &impl Serialize) -> ApiResult<()> {
        let parent = path.parent().unwrap_or(self.root.as_path());
        let json = serde_json::to_vec(value).map_err(|e| ApiError::other(e.to_string()))?;
        if fs::read(path).is_ok_and(|old| old == json) {
            return Ok(());
        }
        self.make_folder(parent)?;
        // A temporary file of its own (the copy for the reader and "Available offline" can
        // write the same book at once), made durable, then one rename (`ryn_api::fs_temp`).
        ryn_api::fs_temp::replace(path, &json).map_err(|e| io(path, e))
    }

    fn dir(&self) -> Option<PathBuf> {
        self.server.lock().clone()
    }

    fn library_dir(&self, library: &LibraryId) -> Option<PathBuf> {
        Some(self.dir()?.join(safe(&library.0)))
    }

    fn book_dir(&self, library: &LibraryId, book: BookId) -> Option<PathBuf> {
        Some(
            self.library_dir(library)?
                .join("books")
                .join(book.0.to_string()),
        )
    }

    pub fn remember_libraries(&self, libraries: &[LibraryInfo]) {
        if let Some(dir) = self.dir() {
            let _ = self.write_json(&dir.join("libraries.json"), &libraries);
        }
    }

    pub fn libraries(&self) -> Option<Vec<LibraryInfo>> {
        read_json(&self.dir()?.join("libraries.json"))
    }

    /// Keeps the rows of the unfiltered list of a library: each book, also of a series that
    /// the list shows as one row, in the order of the IDs, so another sort writes nothing.
    pub fn remember_rows(&self, library: &LibraryId, query: &BookQuery, rows: &[BookRow]) {
        if query.filter != Filter::default() {
            return;
        }
        if let Some(dir) = self.library_dir(library) {
            let mut books: Vec<&BookRow> = ryn_api::book_rows(rows).collect();
            books.sort_unstable_by_key(|row| row.id);
            let _ = self.write_json(&dir.join("rows.json"), &books);
        }
    }

    /// The last rows of a library in the order of `query`, with the highlights that wait in the
    /// queue in their counts. The filters by status, genre, tag, and smart shelf do not apply:
    /// the window shows no status tabs while the server cannot be reached, and a row does not
    /// have the others. A search applies to the title, the authors, and the series, folded as
    /// the library search folds them
    /// ([`ryn_store::cache::search_fold`]). Each word of the search must match, in any
    /// order ([`ryn_search::loose::has_words`]).
    pub fn rows(&self, library: &LibraryId, query: &BookQuery) -> Option<Vec<BookRow>> {
        let dir = self.library_dir(library)?;
        let mut rows: Vec<BookRow> = read_json(&dir.join("rows.json")).or_else(|| {
            // Without a list, the kept books.
            let rows: Vec<BookRow> = self
                .books(library)
                .into_iter()
                .filter_map(|b| self.detail(library, b))
                .map(|d| d.row)
                .collect();
            (!rows.is_empty()).then_some(rows)
        })?;
        self.count_queued_highlights(library, &mut rows);
        rows.retain(|row| chosen(row, &query.filter));
        let words = ryn_search::loose::words(query.filter.text.as_deref().unwrap_or_default());
        if !words.is_empty() {
            rows.retain(|r| {
                let series = r.series.as_ref().map_or("", |s| s.name.as_str());
                let text = search_fold(&format!("{} {} {series}", r.title, r.authors.join(" ")));
                ryn_search::loose::has_words(&text, &words)
            });
        }
        Some(sorted(rows, query))
    }

    fn count_queued_highlights(&self, library: &LibraryId, rows: &mut [BookRow]) {
        let changed: HashSet<BookId> = self
            .queued()
            .iter()
            .filter(|change| change.changes_highlights_or_bookmarks())
            .map(Queued::book)
            .filter_map(|(of, book)| (of == library).then_some(book))
            .collect();
        for row in rows.iter_mut().filter(|row| changed.contains(&row.id)) {
            let Some(detail) = self.detail(library, row.id) else {
                continue;
            };
            let count = |annotations: &[Annotation]| {
                let notes = annotations.iter().filter(|a| a.note.is_some()).count();
                (annotations.len() as u32, notes as u32)
            };
            let before = count(&detail.annotations);
            let after = count(&self.with_queued(library, row.id, detail.annotations));
            row.highlights = (row.highlights + after.0).saturating_sub(before.0);
            row.notes = (row.notes + after.1).saturating_sub(before.1);
        }
    }

    /// Keeps the details of a book that the server gave: for the book screen, and for the
    /// copy of the book, if this Mac keeps one with the same EPUB. A copy with an older
    /// EPUB keeps its details: the next keep replaces the EPUB and the details together.
    /// So a highlight, a note, or a bookmark that another Mac made after the keep shows in
    /// the copy, and an edit of a note offline starts from the note of the server, not from
    /// the note of the day of the keep.
    pub fn remember_detail(&self, library: &LibraryId, detail: &BookDetail) {
        self.remember_screen_detail(library, detail);
        if let Some(dir) = self.book_dir(library, detail.row.id) {
            let file = dir.join("detail.json");
            let _guard = self.details.lock();
            if read_json::<BookDetail>(&file)
                .is_some_and(|old| epub_hashes(&old) == epub_hashes(detail))
            {
                let _ = self.write_json(&file, detail);
            }
        }
    }

    /// Keeps the details of a book for the book screen.
    fn remember_screen_detail(&self, library: &LibraryId, detail: &BookDetail) {
        if let Some(dir) = self.library_dir(library) {
            let _ = self.write_json(
                &dir.join("details")
                    .join(format!("{}.json", detail.row.id.0)),
                detail,
            );
        }
    }

    /// The details of the copy of `book` that this Mac keeps, if it keeps one.
    pub fn copy_detail(&self, library: &LibraryId, book: BookId) -> Option<BookDetail> {
        let dir = self.book_dir(library, book)?;
        if !dir.join("book.epub").is_file() {
            return None;
        }
        read_json(&dir.join("detail.json"))
    }

    pub fn detail(&self, library: &LibraryId, book: BookId) -> Option<BookDetail> {
        read_json(
            &self
                .library_dir(library)?
                .join("details")
                .join(format!("{}.json", book.0)),
        )
    }

    /// The last details of a book as the book screen shows them while the server cannot
    /// be reached (`Backend::book`): with the queued changes of its highlights, notes, and
    /// bookmarks. So the book screen and the Notebook show a note at once after its save,
    /// and an edit of the note starts from the note that waits in the queue, not from the
    /// old one.
    pub fn detail_with_queue(&self, library: &LibraryId, book: BookId) -> Option<BookDetail> {
        let mut detail = self.detail(library, book)?;
        detail.annotations =
            self.with_queued(library, book, std::mem::take(&mut detail.annotations));
        detail.bookmarks =
            self.bookmarks_with_queued(library, book, std::mem::take(&mut detail.bookmarks));
        Some(detail)
    }

    /// Keeps a copy of a book: its reading EPUB `file` and its details. A copy for the
    /// open book only (`for_reader`) goes when the reader closes; a kept book stays.
    ///
    /// When the client opens a book of another server in the reader, it keeps a copy of the
    /// EPUB with the marker file `for-reader`: the user can go on reading the open book if
    /// the server stops. The next open replaces it, and it is not "Available offline". A
    /// kept copy follows the server: if the content hashes of the EPUB files of the book
    /// differ from those of the kept details, the next keep (an online open, or "Available
    /// offline") replaces the EPUB. The images of each EPUB have their own folder, and the
    /// next offline open removes the folders of older EPUBs.
    pub fn keep_book(
        &self,
        library: &LibraryId,
        detail: &BookDetail,
        file: &Path,
        for_reader: bool,
    ) -> ApiResult<()> {
        let dir = self
            .book_dir(library, detail.row.id)
            .ok_or_else(|| ApiError::invalid(text!("client-books-always-available")))?;
        self.make_folder(&dir)?;
        let kept = dir.join("book.epub").is_file() && !dir.join("for-reader").exists();
        let target = dir.join("book.epub");
        // A copy for the reader gets its marker before its EPUB: until then, a count of the
        // kept books would take it for a kept book.
        if for_reader && !kept {
            fs::write(dir.join("for-reader"), b"").map_err(|e| io(&dir, e))?;
        }
        // A server file never changes at its path, but the book can get another EPUB (a
        // new conversion): the copy follows the content hashes of the details.
        let same = read_json::<BookDetail>(&dir.join("detail.json"))
            .is_some_and(|old| epub_hashes(&old) == epub_hashes(detail));
        let had_copy = target.is_file();
        if !had_copy || !same {
            // Not UI text: the name of a temporary file.
            let temp = dir.join(ryn_api::fs_temp::temporary_name("book.epub"));
            // The copy is durable before its rename, and the rename with its folder. On an
            // error the temporary file goes.
            let copied = fs::copy(file, &temp)
                // A sync needs a handle that can write (Windows: `FlushFileBuffers`).
                .and_then(|_| {
                    fs::OpenOptions::new()
                        .write(true)
                        .open(&temp)
                        .and_then(|copy| copy.sync_all())
                })
                .and_then(|()| fs::rename(&temp, &target));
            if let Err(error) = copied {
                let _ = fs::remove_file(&temp);
                return Err(io(&target, error));
            }
            // The rename reaches the disk with the folder. If that sync fails (a disk
            // error), the rename can be lost: the step fails, and a new copy goes, so the
            // book does not show as kept without its details.
            if let Err(error) = ryn_api::fs_temp::sync_folder_checked(&dir) {
                if !had_copy {
                    let _ = fs::remove_file(&target);
                }
                return Err(io(&dir, error));
            }
            // The images of the old EPUB stay while a document of it may be open: the
            // next open of the copy removes them.
        }
        let _guard = self.details.lock();
        self.write_json(&dir.join("detail.json"), detail)?;
        if !for_reader || kept {
            let _ = fs::remove_file(dir.join("for-reader"));
        }
        self.remember_screen_detail(library, detail);
        Ok(())
    }

    pub fn forget_book(&self, library: &LibraryId, book: BookId) -> ApiResult<()> {
        if let Some(dir) = self.book_dir(library, book) {
            let _ = fs::remove_dir_all(dir);
        }
        Ok(())
    }

    pub fn forget_reader_copy(&self, library: &LibraryId, book: BookId) {
        if let Some(dir) = self.book_dir(library, book)
            && dir.join("for-reader").exists()
        {
            let _ = fs::remove_dir_all(dir);
        }
    }

    pub fn books(&self, library: &LibraryId) -> Vec<BookId> {
        let Some(dir) = self.library_dir(library) else {
            return Vec::new();
        };
        let mut books: Vec<BookId> = fs::read_dir(dir.join("books"))
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| {
                e.path().join("book.epub").is_file() && !e.path().join("for-reader").exists()
            })
            .filter_map(|e| e.file_name().to_str()?.parse().ok().map(BookId))
            .collect();
        books.sort();
        books
    }

    /// The folders of the kept books of every library of the server: not the copies for
    /// the reader only.
    fn kept_dirs(&self) -> Vec<PathBuf> {
        let Some(dir) = self.dir() else {
            return Vec::new();
        };
        fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .flat_map(|library| {
                fs::read_dir(library.path().join("books"))
                    .into_iter()
                    .flatten()
            })
            .flatten()
            .map(|book| book.path())
            .filter(|dir| dir.join("book.epub").is_file() && !dir.join("for-reader").exists())
            .collect()
    }

    pub fn kept_storage(&self) -> OfflineBooks {
        let dirs = self.kept_dirs();
        OfflineBooks {
            books: dirs.len() as u32,
            bytes: dirs.iter().map(|dir| tree_size(dir)).sum(),
        }
    }

    /// Removes every kept book of the server. The queue stays.
    pub fn forget_all_kept(&self) -> ApiResult<()> {
        for dir in self.kept_dirs() {
            fs::remove_dir_all(&dir).map_err(|e| io(&dir, e))?;
        }
        Ok(())
    }

    pub fn book_file(&self, library: &LibraryId, book: BookId) -> Option<PathBuf> {
        let file = self.book_dir(library, book)?.join("book.epub");
        file.is_file().then_some(file)
    }

    /// Opens the kept copy of `book` in the reader. A book that opens from its copy while the
    /// server cannot be reached reads from the copy until it closes: only a book that opened
    /// on the server (`Offline::opened_on_server`) opens there again after a flush.
    pub fn open_reader(&self, library: &LibraryId, book: BookId) -> ApiResult<ReaderBook> {
        let reader = self.open_copy(library, book)?;
        // The reading goes on without the server: its reading there ends first.
        let _ = self.close_on_server(library, book);
        Ok(reader)
    }

    /// Opens the kept copy of `book` for its text. The reading of the book on the server
    /// goes on.
    pub fn open_copy(&self, library: &LibraryId, book: BookId) -> ApiResult<ReaderBook> {
        let unavailable = || ApiError::new(ErrorKind::Network, text!("client-not-offline"));
        let dir = self.book_dir(library, book).ok_or_else(unavailable)?;
        let file = dir.join("book.epub");
        if !file.is_file() {
            return Err(unavailable());
        }
        let detail: BookDetail = read_json(&dir.join("detail.json")).ok_or_else(unavailable)?;
        // The images of each EPUB have a folder of their own: a document of the old EPUB
        // that is still open writes its images into its own folder, not under names that
        // the new EPUB uses.
        let images = images_dir(&dir, &detail);
        let doc =
            ReaderDoc::open(&file, &images).map_err(|e| ryn_core::book_file_error(&file, e))?;
        let hash = detail
            .reading_epub()
            .map(|f| f.content_hash.clone())
            .unwrap_or_default();
        let group = detail
            .file_group_hashes()
            .into_iter()
            .map(str::to_owned)
            .collect();
        // A copy that was made while a page turn waits has no `position.json`
        // ([`Offline::remember_server_position`]).
        let position = self
            .queued_position(library, book)
            .or_else(|| read_json(&dir.join("position.json")));
        let mut reader = ReaderBook {
            opened_from_device: None,
            book,
            title: detail.row.title.clone(),
            chapters: doc.chapters().to_vec(),
            chapter_lengths: doc.chapter_lengths(),
            toc: doc.toc().to_vec(),
            position,
            language: detail.row.languages.first().cloned(),
            bookmarks: Vec::new(),
        };
        reader.set_bookmarks(self.bookmarks_with_queued(library, book, detail.bookmarks.clone()));
        let annotations = self.with_queued(library, book, detail.annotations.clone());
        *self.open.lock() = Some(OpenCopy {
            library: library.clone(),
            book,
            doc,
            file: file.clone(),
            hash,
            group,
            annotations,
        });
        // The document of an older EPUB closed with the line above: its images go.
        for entry in fs::read_dir(&dir).into_iter().flatten().flatten() {
            let path = entry.path();
            let name = entry.file_name();
            if name.to_string_lossy().starts_with("images") && path != images {
                let _ = fs::remove_dir_all(&path);
            }
        }
        Ok(reader)
    }

    /// True if the reader reads `book` from this Mac's copy.
    pub fn is_open(&self, library: &LibraryId, book: BookId) -> bool {
        self.open
            .lock()
            .as_ref()
            .is_some_and(|o| o.library == *library && o.book == book)
    }

    pub fn reader_chapter(
        &self,
        library: &LibraryId,
        book: BookId,
        index: u32,
    ) -> ApiResult<RenderChapter> {
        let open = self.open.lock();
        let open = open
            .as_ref()
            .filter(|o| o.library == *library && o.book == book)
            .ok_or_else(|| ApiError::not_found(text!("client-book-not-open")))?;
        let mut chapter = open
            .doc
            .chapter(index as usize)
            .map_err(|e| ryn_core::book_file_error(&open.file, e))?;
        let group: Vec<&str> = open.group.iter().map(String::as_str).collect();
        chapter.highlights = open
            .doc
            .place_highlights(index as usize, &group, &open.annotations);
        Ok(chapter)
    }

    /// Closes the copy if it is open; true if it was.
    pub fn close_reader(&self, library: &LibraryId, book: BookId) -> bool {
        let mut open = self.open.lock();
        if open
            .as_ref()
            .is_some_and(|o| o.library == *library && o.book == book)
        {
            *open = None;
            return true;
        }
        false
    }

    /// Find in the book needs the text that the server holds: while the server cannot be
    /// reached, a search finds nothing.
    pub fn search_book(
        &self,
        _library: &LibraryId,
        _book: BookId,
        query: &str,
    ) -> ApiResult<BookSearch> {
        Ok(BookSearch {
            query: query.to_owned(),
            matches: Vec::new(),
        })
    }

    pub fn match_contexts(
        &self,
        _library: &LibraryId,
        _book: BookId,
        _matches: &[BookMatch],
    ) -> ApiResult<Vec<MatchContext>> {
        Ok(Vec::new())
    }

    fn queue_file(&self) -> Option<PathBuf> {
        Some(self.dir()?.join("queue.jsonl"))
    }

    /// The lock of the queue file `file`, for one read, append, or rewrite of it.
    fn hold_queue(&self, file: &Path) -> QueueLock<'_> {
        let threads = self.queue.lock();
        QueueLock {
            _file: ryn_api::fs_temp::hold_lock(&file.with_file_name("queue.lock")),
            _threads: threads,
        }
    }

    /// The lock of a whole flush of the queue file `file`. A flush takes it before
    /// [`Offline::hold_queue`], never after it.
    fn hold_flush(&self, file: &Path) -> QueueLock<'_> {
        let threads = self.flushing.lock();
        QueueLock {
            _file: ryn_api::fs_temp::hold_lock(&file.with_file_name("flush.lock")),
            _threads: threads,
        }
    }

    fn push(&self, change: &Queued) -> ApiResult<()> {
        self.push_all(std::slice::from_ref(change))
    }

    /// A new mark: the unique ID of a line of the queue.
    pub fn new_mark() -> String {
        uuid::Uuid::new_v4().simple().to_string()
    }

    /// Runs `queue`, which queues `change`, for a change that the client sent online with
    /// `mark` and that failed with a network error: the server may have applied it, so
    /// the change joins the queue with the same mark, and the flush does not apply it
    /// again ([`ryn_api::calls::OfflineCalls::send_queued`]).
    pub fn queue_lost<T>(
        &self,
        change: &Queued,
        mark: &str,
        queue: impl FnOnce() -> ApiResult<T>,
    ) -> ApiResult<T> {
        *self.lost.lock() = Some((change.clone(), mark.to_owned()));
        let queued = queue();
        *self.lost.lock() = None;
        queued
    }

    /// Appends `changes` to the queue, with one write to the disk.
    fn push_all(&self, changes: &[Queued]) -> ApiResult<()> {
        let file = self.queue_file().ok_or_else(|| {
            ApiError::new(ErrorKind::Network, text!("client-other-mac-unreachable"))
        })?;
        let parent = file.parent().unwrap_or(self.root.as_path());
        // The folder first: the lock file is in it.
        self.make_folder(parent)?;
        let _guard = self.hold_queue(&file);
        let mut line = Vec::new();
        for change in changes {
            let mut value =
                serde_json::to_value(change).map_err(|e| ApiError::other(e.to_string()))?;
            if let Some(object) = value.as_object_mut() {
                let lost = self
                    .lost
                    .lock()
                    .take_if(|(lost, _)| lost.same_change(change));
                let id = lost.map_or_else(Offline::new_mark, |(_, mark)| mark);
                object.insert("n".into(), id.into());
            }
            serde_json::to_writer(&mut line, &value).map_err(|e| ApiError::other(e.to_string()))?;
            line.push(b'\n');
        }
        let new = !file.exists();
        if let Err(error) = append_lines(&file, line) {
            if new {
                let _ = fs::remove_file(&file);
            }
            return Err(io(&file, error));
        }
        // A new queue file reaches the disk with its folder: a power loss must not take
        // it back. If that sync fails (a full disk, a disk error), the file can be lost:
        // the change fails with the message of the fault, and the new file goes.
        if new && let Err(error) = ryn_api::fs_temp::sync_folder_checked(parent) {
            let _ = fs::remove_file(&file);
            return Err(io(parent, error));
        }
        Ok(())
    }

    pub fn has_queued(&self) -> bool {
        self.queue_file()
            .and_then(|file| fs::metadata(file).ok())
            .is_some_and(|meta| meta.len() > 0)
    }

    /// The changes that wait, as [`Offline::read_queued`] gives them; a queue file that
    /// does not read gives none.
    pub fn queued(&self) -> Vec<Queued> {
        self.read_queued().unwrap_or_default()
    }

    /// The changes that wait. No queue file is no change. A queue file that does not read
    /// (a disk error, no permission), or that is gone with the app folder, gives the
    /// message of its fault: the user never reads "nothing waits" for changes that the
    /// disk holds (the module doc of `lib.rs`, "Faults of the computer").
    pub fn read_queued(&self) -> ApiResult<Vec<Queued>> {
        let Some(file) = self.queue_file() else {
            return Ok(Vec::new());
        };
        let _guard = self.hold_queue(&file);
        Ok(Self::lines(&file, !self.app_folder_gone())?
            .iter()
            .filter_map(|line| serde_json::from_str(line).ok())
            .collect())
    }

    /// A count of the changes that wait, as [`Offline::read_pending`] gives it; a queue
    /// file that does not read counts nothing.
    pub fn pending(&self) -> PendingChanges {
        self.read_pending().unwrap_or_default()
    }

    /// A count of the changes that wait, for the sidebar (`Backend::pending_changes`): the
    /// books with new progress or a new status, the highlights and notes that are new,
    /// changed, or deleted, the bookmarks that are new or removed, and the saved words. A
    /// highlight or a bookmark that was made and deleted while the server could not be
    /// reached does not count. A queue
    /// file that does not read gives the message of its fault ([`Offline::read_queued`]).
    pub fn read_pending(&self) -> ApiResult<PendingChanges> {
        let mut books = HashSet::new();
        let mut highlights = HashSet::new();
        let mut made_here = HashSet::new();
        let mut bookmarks = HashSet::new();
        let mut new_marks = HashSet::new();
        let mut words = HashSet::new();
        for change in self.read_queued()? {
            match change {
                Queued::Position { library, book, .. }
                | Queued::Progress { library, book, .. }
                | Queued::Status { library, book, .. } => {
                    books.insert((library, book));
                }
                Queued::Highlight { local_id, .. } => {
                    made_here.insert(local_id.clone());
                    highlights.insert(local_id);
                }
                Queued::Update { id, .. } => {
                    highlights.insert(id);
                }
                Queued::Delete { id, .. } => {
                    if made_here.remove(&id) {
                        highlights.remove(&id);
                    } else {
                        highlights.insert(id);
                    }
                }
                Queued::Bookmark { bookmark, .. } => {
                    new_marks.insert(bookmark.id.clone());
                    bookmarks.insert(bookmark.id);
                }
                Queued::BookmarkRemoved { id, .. } => {
                    if new_marks.remove(&id) {
                        bookmarks.remove(&id);
                    } else {
                        bookmarks.insert(id);
                    }
                }
                Queued::Word { term, .. } => {
                    words.insert(word_key(&term));
                }
                Queued::Close { .. } => {}
            }
        }
        Ok(PendingChanges {
            books: books.len() as u32,
            highlights: highlights.len() as u32,
            bookmarks: bookmarks.len() as u32,
            words: words.len() as u32,
        })
    }

    pub fn queue_position(
        &self,
        library: &LibraryId,
        book: BookId,
        position: &ReadingPosition,
    ) -> ApiResult<()> {
        if let Some(dir) = self.book_dir(library, book) {
            let _ = self.write_json(&dir.join("position.json"), position);
        }
        self.close_on_server(library, book)?;
        self.push(&Queued::Position {
            library: library.clone(),
            book,
            position: position.clone(),
            at: Some(ryn_api::Timestamp::now()),
        })
    }

    /// Queues the close of the reading of `book` on the server, once until the book opens
    /// on the server again: the reading goes on without the server.
    fn close_on_server(&self, library: &LibraryId, book: BookId) -> ApiResult<()> {
        let key = (library.clone(), book);
        if self.closed.lock().contains(&key) {
            return Ok(());
        }
        self.push(&Queued::Close {
            library: library.clone(),
            book,
        })?;
        self.closed.lock().insert(key);
        Ok(())
    }

    /// Queues the close of a book whose reading went on without the server.
    pub fn queue_close(&self, library: &LibraryId, book: BookId) -> ApiResult<()> {
        self.closed.lock().insert((library.clone(), book));
        self.push(&Queued::Close {
            library: library.clone(),
            book,
        })
    }

    /// The book opened on the server: a later reading without the server ends this reading
    /// first.
    pub fn opened_on_server(&self, library: &LibraryId, book: BookId, reading: OpenReading) {
        let key = (library.clone(), book);
        self.closed.lock().remove(&key);
        self.reopen.lock().remove(&key);
        self.reading.lock().insert(key, reading);
    }

    /// True if a reading waits to open on the server again after a flush.
    pub fn wants_reopen(&self) -> bool {
        !self.reopen.lock().is_empty()
    }

    pub fn reader_closed(&self, library: &LibraryId, book: BookId) {
        let key = (library.clone(), book);
        self.reading.lock().remove(&key);
        self.reopen.lock().remove(&key);
    }

    /// The place of the last page turn of `book` that waits in the queue: newer than the
    /// place that the server stored.
    pub fn queued_position(&self, library: &LibraryId, book: BookId) -> Option<ReadingPosition> {
        self.queued()
            .into_iter()
            .rev()
            .find_map(|change| match change {
                Queued::Position {
                    library: l,
                    book: b,
                    position,
                    ..
                } if l == *library && b == book => Some(position),
                _ => None,
            })
    }

    /// True if a change that the reader of `book` shows waits in the queue: a page turn, a
    /// highlight, or a bookmark. A queue that does not read can hold one.
    pub fn reading_waits(&self, library: &LibraryId, book: BookId) -> bool {
        let Ok(queued) = self.read_queued() else {
            return true;
        };
        queued.iter().any(|change| {
            change.book() == (library, book)
                && (matches!(change, Queued::Position { .. })
                    || change.changes_highlights_or_bookmarks())
        })
    }

    /// Keeps the reading position of a kept book while the other Mac can be reached, so
    /// the copy opens at the same place.
    pub fn remember_position(&self, library: &LibraryId, book: BookId, position: &ReadingPosition) {
        if let Some(dir) = self
            .book_dir(library, book)
            .filter(|d| d.join("book.epub").is_file())
        {
            let _ = self.write_json(&dir.join("position.json"), position);
        }
    }

    /// Keeps the reading position that the server stored for a kept book (at "Available
    /// offline", and at an open of the book on the server), so the copy opens where the
    /// reading stopped on any Mac. Without a position (a finished book), the copy opens at the
    /// start, as the server does. A page turn of this Mac that waits in the queue is
    /// newer: the copy keeps its place then. A queue that does not read can hold such a page
    /// turn, so the copy keeps its place then too.
    pub fn remember_server_position(
        &self,
        library: &LibraryId,
        book: BookId,
        position: Option<&ReadingPosition>,
    ) {
        let Ok(queued) = self.read_queued() else {
            return;
        };
        let page_waits = queued.iter().any(|change| {
            matches!(change, Queued::Position { library: l, book: b, .. }
                if l == library && *b == book)
        });
        if page_waits {
            return;
        }
        match position {
            Some(position) => self.remember_position(library, book, position),
            None => {
                if let Some(dir) = self.book_dir(library, book) {
                    let _ = fs::remove_file(dir.join("position.json"));
                }
            }
        }
    }

    /// True if the reader of this Mac shows `book` from the server now.
    pub fn is_reading(&self, library: &LibraryId, book: BookId) -> bool {
        self.reading.lock().contains_key(&(library.clone(), book))
    }

    pub fn queue_progress(&self, library: &LibraryId, book: BookId, percent: f32) -> ApiResult<()> {
        self.push(&Queued::Progress {
            library: library.clone(),
            book,
            percent,
            at: Some(ryn_api::Timestamp::now()),
        })
    }

    /// Keeps a status change in the queue, and shows it in the last details and the last
    /// list of the book, so the book screen shows it at once.
    pub fn queue_status(
        &self,
        library: &LibraryId,
        book: BookId,
        status: Option<ReadingStatus>,
    ) -> ApiResult<()> {
        self.queue_statuses(library, &[book], status)
    }

    /// [`Offline::queue_status`] for each of `books`, with one write of the queue and of
    /// the last list.
    pub fn queue_statuses(
        &self,
        library: &LibraryId,
        books: &[BookId],
        status: Option<ReadingStatus>,
    ) -> ApiResult<()> {
        let now = ryn_api::Timestamp::now();
        let changes: Vec<Queued> = books
            .iter()
            .map(|&book| Queued::Status {
                library: library.clone(),
                book,
                status,
                at: Some(now),
            })
            .collect();
        self.push_all(&changes)?;
        let _guard = self.details.lock();
        for &book in books {
            if let Some(mut detail) = self.detail(library, book) {
                detail.row.status = status;
                self.remember_screen_detail(library, &detail);
            }
            if let Some(dir) = self.book_dir(library, book)
                && let Some(mut detail) = read_json::<BookDetail>(&dir.join("detail.json"))
            {
                detail.row.status = status;
                let _ = self.write_json(&dir.join("detail.json"), &detail);
            }
        }
        if let Some(dir) = self.library_dir(library)
            && let Some(mut rows) = read_json::<Vec<BookRow>>(&dir.join("rows.json"))
        {
            let books: HashSet<BookId> = books.iter().copied().collect();
            for row in rows.iter_mut().filter(|r| books.contains(&r.id)) {
                row.status = status;
            }
            Writes::count(&self.writes.rows);
            let _ = self.write_json(&dir.join("rows.json"), &rows);
        }
        Ok(())
    }

    pub fn queue_word(&self, term: &str, library: &LibraryId, book: BookId) -> ApiResult<()> {
        self.push(&Queued::Word {
            term: term.to_owned(),
            library: library.clone(),
            book,
        })
    }

    /// Makes a highlight in the copy of the book and keeps it in the queue.
    pub fn queue_highlight(
        &self,
        library: &LibraryId,
        book: BookId,
        new: &NewHighlight,
    ) -> ApiResult<Annotation> {
        let annotation = {
            let open = self.open.lock();
            let open = open
                .as_ref()
                .filter(|o| o.library == *library && o.book == book)
                .ok_or_else(|| {
                    ApiError::new(ErrorKind::Network, text!("client-other-mac-unreachable"))
                })?;
            made_now(build_highlight(
                &open.doc,
                &open.hash,
                new,
                uuid::Uuid::new_v4().hyphenated().to_string(),
            )?)
        };
        self.push(&Queued::Highlight {
            library: library.clone(),
            book,
            local_id: annotation.id.clone(),
            highlight: new.clone(),
            annotation: Box::new(annotation.clone()),
        })?;
        if let Some(open) = self.open.lock().as_mut() {
            open.annotations.push(annotation.clone());
        }
        Ok(annotation)
    }

    pub fn queue_update(
        &self,
        library: &LibraryId,
        book: BookId,
        id: &str,
        change: &HighlightChange,
    ) -> ApiResult<()> {
        self.push(&Queued::Update {
            library: library.clone(),
            book,
            id: id.to_owned(),
            change: change.clone(),
        })?;
        if let Some(open) = self.open.lock().as_mut()
            && let Some(a) = open.annotations.iter_mut().find(|a| a.id == id)
        {
            apply_change(a, change);
        }
        Ok(())
    }

    pub fn queue_delete(&self, library: &LibraryId, book: BookId, id: &str) -> ApiResult<()> {
        self.push(&Queued::Delete {
            library: library.clone(),
            book,
            id: id.to_owned(),
        })?;
        if let Some(open) = self.open.lock().as_mut() {
            open.annotations.retain(|a| a.id != id);
        }
        Ok(())
    }

    /// A new bookmark of a page of a comic that the reader shows from the server: a comic has no
    /// copy and no text. `None` for a book.
    pub fn comic_bookmark(
        &self,
        library: &LibraryId,
        book: BookId,
        position: &ReadingPosition,
    ) -> Option<Bookmark> {
        let reading = self.reading.lock();
        let comic = reading.get(&(library.clone(), book))?.comic;
        comic.then(|| Bookmark {
            id: uuid::Uuid::new_v4().hyphenated().to_string(),
            position: position.clone(),
            title: None,
            text: String::new(),
            created: ryn_api::Timestamp::now(),
        })
    }

    /// Marks `position` in the copy of the book and keeps the bookmark in the queue.
    ///
    /// A bookmark of a book that reads from its copy is made on this Mac, with its ID and
    /// its time, from the text of the copy. A copy opens with the bookmarks of its kept
    /// details and the changes of the queue. The flush stores the bookmark with
    /// `Backend::put_bookmark`, so a bookmark whose answer was lost replaces itself. As with
    /// a highlight, a bookmark made on the server shows in a copy after the next keep of the
    /// details.
    pub fn queue_bookmark(
        &self,
        library: &LibraryId,
        book: BookId,
        position: &ReadingPosition,
    ) -> ApiResult<Bookmark> {
        let bookmark = {
            let open = self.open.lock();
            let open = open
                .as_ref()
                .filter(|o| o.library == *library && o.book == book)
                .ok_or_else(|| {
                    ApiError::new(ErrorKind::Network, text!("client-other-mac-unreachable"))
                })?;
            open.doc
                .bookmark(
                    position,
                    uuid::Uuid::new_v4().hyphenated().to_string(),
                    ryn_api::Timestamp::now(),
                )
                .ok_or_else(|| {
                    // Not UI text: an error for developers: the reader asks only for a chapter of the book.
                    ApiError::invalid(format!("the book has no chapter {}", position.chapter))
                })?
        };
        self.queue_made_bookmark(library, book, &bookmark)?;
        Ok(bookmark)
    }

    pub fn queue_made_bookmark(
        &self,
        library: &LibraryId,
        book: BookId,
        bookmark: &Bookmark,
    ) -> ApiResult<()> {
        self.push(&Queued::Bookmark {
            library: library.clone(),
            book,
            bookmark: bookmark.clone(),
        })
    }

    pub fn queue_bookmark_removal(
        &self,
        library: &LibraryId,
        book: BookId,
        id: &str,
    ) -> ApiResult<()> {
        self.push(&Queued::BookmarkRemoved {
            library: library.clone(),
            book,
            id: id.to_owned(),
        })
    }

    fn bookmarks_with_queued(
        &self,
        library: &LibraryId,
        book: BookId,
        mut bookmarks: Vec<Bookmark>,
    ) -> Vec<Bookmark> {
        for change in self.queued() {
            if change.book() == (library, book) {
                change.apply_to_bookmarks(&mut bookmarks);
            }
        }
        bookmarks
    }

    /// The highlights of `book` with the queued changes applied.
    fn with_queued(
        &self,
        library: &LibraryId,
        book: BookId,
        mut annotations: Vec<Annotation>,
    ) -> Vec<Annotation> {
        for change in self.queued() {
            if change.book() == (library, book) {
                change.apply_to_highlights(&mut annotations);
            }
        }
        annotations
    }

    /// Writes a change of the highlights or the bookmarks of a book that reached the
    /// server into the details that this Mac keeps of the book: the details of a kept
    /// copy (`books/<book>/detail.json`) and the last details of the book screen. So the
    /// copy and the book screen show the change also after it left the queue, and the
    /// next edit of a note in the copy starts from the note that the server has. The
    /// flush calls it for each change that it sent, and [`crate::Client`] for each online
    /// change.
    pub fn keep_sent(&self, change: &Queued) {
        if !change.changes_highlights_or_bookmarks() {
            return;
        }
        let (library, book) = change.book();
        self.change_details(library, book, |detail| {
            change.apply_to_highlights(&mut detail.annotations);
            change.apply_to_bookmarks(&mut detail.bookmarks);
        });
    }

    /// [`Offline::keep_sent`] for a highlight that the server stored: a new one, or one
    /// that came back with Undo.
    pub fn keep_sent_highlight(&self, library: &LibraryId, book: BookId, annotation: &Annotation) {
        self.change_details(library, book, |detail| {
            add_highlight(&mut detail.annotations, annotation)
        });
    }

    /// Applies `change` to the kept details of `book`: of its kept copy, and of the book
    /// screen.
    fn change_details(&self, library: &LibraryId, book: BookId, change: impl Fn(&mut BookDetail)) {
        let files = [
            self.book_dir(library, book)
                .map(|dir| dir.join("detail.json")),
            self.library_dir(library)
                .map(|dir| dir.join("details").join(format!("{}.json", book.0))),
        ];
        // A detail that cannot be written stays as it was: the queue no longer holds the
        // change, and the next keep of the details takes it from the server.
        let _guard = self.details.lock();
        for file in files.into_iter().flatten() {
            if let Some(mut detail) = read_json::<BookDetail>(&file) {
                change(&mut detail);
                let _ = self.write_json(&file, &detail);
            }
        }
    }

    /// Sends the queued changes to `backend` in order, and gives the changes that the
    /// server refused for good, in order. A refused change leaves the queue, and the kept
    /// details of the book do not take it: the caller loads its book again from the server.
    /// Any other error (a network error, or an error of the disk of the server) stops, and
    /// the change and the rest wait. The changes that the server refused before the stop
    /// stay in this `Offline`: the next flush gives them, or [`Offline::take_refused`]. A
    /// change of a newer version of the app stops the flush too, with `client-queue-newer`:
    /// it stays in the queue, and the changes after it wait.
    ///
    /// A change that the server refuses for good is one with `ErrorKind::NotFound` (the book
    /// or the highlight is gone), `ErrorKind::Forbidden`, or `ErrorKind::Invalid`. Any other
    /// error, for example `ErrorKind::Io` when the disk of the server is full or the volume
    /// of the library is away, stops the flush as a network error does, and the flush
    /// returns it.
    ///
    /// After each change that it sends, the flush writes its mark to
    /// `Offline/<server_id>/sent`. It removes the sent changes from the head of the queue
    /// after every 64 changes, at the end, and when it stops. The 64 stays below `KEPT_MARKS`
    /// (`crates/ryn-core/src/queued.rs`), the marks that the server keeps for each Mac, so the
    /// mark of each change that can go again is still on the server. If the app stops during a
    /// flush, the next flush skips the changes up to the last one in `sent`: no change that
    /// reached the server goes again, except the one that was on the way, and the server
    /// does not apply that one twice (its mark).
    ///
    /// One flush runs at a time, over all processes: a second one waits, then finds only what
    /// the first left. Each change leaves the queue file only after it was sent, and a change
    /// that is queued during the flush is appended behind it, so it is sent or still waits. The
    /// server IDs of the new highlights are kept in `ids.json` next to the queue: an update or
    /// a delete of a highlight made offline finds its server ID also after a flush that
    /// stopped, and after the app opened again.
    pub fn flush(&self, backend: &dyn Backend) -> ApiResult<Vec<Queued>> {
        self.flush_with(&|change, mark, id_of| send(backend, change, mark, id_of))?;
        // A reader that stayed open through a drop of the connection reads on from the
        // server: its reading starts there again, so the time after the reconnect
        // counts and the gap does not. A reader that went on from the copy goes back to
        // the server: its next chapter comes from the server, and its pages go online.
        // What the reader shows does not change. A book stays here until it opened, so a
        // second drop right after the flush does not lose it: if the open meets a network
        // error, the next flush tries it again.
        let reopen: Vec<(LibraryId, BookId)> = self.reopen.lock().iter().cloned().collect();
        for (library, book) in reopen {
            let key = (library.clone(), book);
            let reading = self.reading.lock().get(&key).copied();
            let Some(OpenReading { comic, private }) = reading else {
                self.reopen.lock().remove(&key);
                continue;
            };
            let opened = match (comic, private) {
                (true, false) => backend.open_comic(&library, book).map(|_| ()),
                (true, true) => backend.open_comic_privately(&library, book).map(|_| ()),
                (false, false) => backend.open_reader(&library, book).map(|_| ()),
                (false, true) => backend.open_reader_privately(&library, book).map(|_| ()),
            };
            match opened {
                Ok(()) => {
                    self.close_reader(&library, book);
                    self.closed.lock().remove(&key);
                    self.reopen.lock().remove(&key);
                }
                // The server refused it (the book is gone): nothing to try again.
                Err(error) if error.kind != ErrorKind::Network => {
                    self.reopen.lock().remove(&key);
                }
                Err(_) => {}
            }
        }
        Ok(self.take_refused())
    }

    /// Takes the changes that the server refused for good since the last take, in order:
    /// also those of a flush that stopped with an error. A second call gives only what
    /// the server refused after the first.
    pub fn take_refused(&self) -> Vec<Queued> {
        std::mem::take(&mut *self.refused.lock())
    }

    fn flush_with(&self, send: &Sender) -> ApiResult<()> {
        let (Some(file), Some(ids_file), Some(sent_file)) =
            (self.queue_file(), self.ids_file(), self.sent_file())
        else {
            return Ok(());
        };
        let _flushing = self.hold_flush(&file);
        let mut ids: HashMap<String, String> = read_json(&ids_file).unwrap_or_default();
        loop {
            // The queue as it is now; what is pushed meanwhile comes in the next round.
            let lines = {
                let _guard = self.hold_queue(&file);
                Self::lines(&file, !self.app_folder_gone())?
            };
            if lines.is_empty() {
                break;
            }
            let marks: Vec<Option<String>> = lines
                .iter()
                .map(|line| serde_json::from_str::<Mark>(line).ok().map(|m| m.n))
                .collect();
            // The changes before the last one that was sent, and that one, were sent
            // before the app stopped: they go without being sent again.
            let last_sent = fs::read_to_string(&sent_file).ok();
            let start = last_sent
                .and_then(|n| marks.iter().position(|m| m.as_deref() == Some(n.trim())))
                .map_or(0, |at| at + 1);
            // The lines before `at` were sent, and those before `dropped` left the file.
            let mut dropped = 0;
            for (at, (line, mark)) in lines.iter().zip(&marks).enumerate().skip(start) {
                let change: Option<Queued> = serde_json::from_str(line).ok();
                // A change of a newer version of the app (an object of JSON that this
                // version does not read) stays in the queue, and the flush stops at it: the
                // changes after it wait behind it, in their order. A line that is no JSON
                // is a part of a line that a stop of the process left: no version wrote it
                // as a change, and it goes.
                if change.is_none()
                    && serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(line)
                        .is_ok()
                {
                    self.drop_sent(&file, &lines[dropped..at])?;
                    return Err(ApiError::other(text!("client-queue-newer")));
                }
                if let Some(change) = change
                    && !matches!(&change, Queued::Highlight { local_id, .. }
                        if ids.contains_key(local_id))
                {
                    let id_of = |id: &str| ids.get(id).cloned().unwrap_or_else(|| id.to_owned());
                    let sent = send(&change, mark.as_deref().unwrap_or_default(), &id_of);
                    // The kept details take the change before it leaves the queue: a copy
                    // that opens after the flush shows it. If the app stops first, the
                    // change goes again, and applies to the details again with the same
                    // result.
                    if sent.is_ok() {
                        self.keep_sent(&change);
                    }
                    match (sent, &change) {
                        (Err(error), _) if error.kind == ErrorKind::Network => {
                            self.drop_sent(&file, &lines[dropped..at])?;
                            return Err(ApiError::new(
                                ErrorKind::Network,
                                text!("client-other-mac-unreachable"),
                            ));
                        }
                        // The server did not store the change, but did not refuse it
                        // either (its disk is full, the volume of the library is away):
                        // the change and the changes after it wait for the next flush.
                        (Err(error), _) if !refuses(&error) => {
                            self.drop_sent(&file, &lines[dropped..at])?;
                            return Err(error);
                        }
                        // Refused for good: the change leaves the queue below, and waits
                        // for the caller in the refused changes.
                        (Err(_), _) => self.refused.lock().push(change.clone()),
                        (Ok(Some(server_id)), Queued::Highlight { local_id, .. }) => {
                            // Kept before the change leaves the queue: if the app stops
                            // first, the next flush skips the highlight.
                            ids.insert(local_id.clone(), server_id);
                            self.write_json(&ids_file, &ids)?;
                        }
                        (Ok(_), Queued::Close { library, book }) => {
                            let key = (library.clone(), *book);
                            if self.reading.lock().contains_key(&key) {
                                self.reopen.lock().insert(key);
                            }
                        }
                        _ => {}
                    }
                }
                // The mark of the last change that was sent: a status or a progress is
                // not the same when it goes again after later changes. A small write
                // after each change keeps the flush linear; a write without a sync
                // survives a stop of the app.
                if let Some(mark) = mark {
                    let _ = fs::write(&sent_file, mark);
                }
                if at + 1 - dropped >= BATCH {
                    self.drop_sent(&file, &lines[dropped..=at])?;
                    dropped = at + 1;
                }
            }
            self.drop_sent(&file, &lines[dropped..])?;
        }
        let _ = fs::remove_file(&sent_file);
        // Nothing waits: the open copy alone can still name a highlight by its local ID.
        if !ids.is_empty() && self.open.lock().is_none() {
            let _ = fs::remove_file(&ids_file);
        }
        Ok(())
    }

    fn ids_file(&self) -> Option<PathBuf> {
        Some(self.dir()?.join("ids.json"))
    }

    /// The mark of the last queued change that a flush sent.
    fn sent_file(&self) -> Option<PathBuf> {
        Some(self.dir()?.join("sent"))
    }

    /// The lines of the queue file. The caller holds the queue lock. A missing file has no
    /// line if `missing_is_empty`, else it gives the message of its fault: the app folder
    /// that holds it is gone. A line that a stop of the process cut in the middle of a
    /// character does not hide the other lines: it reads as a line that does not parse.
    fn lines(file: &Path, missing_is_empty: bool) -> ApiResult<Vec<String>> {
        match fs::read(file) {
            Ok(bytes) => Ok(String::from_utf8_lossy(&bytes)
                .lines()
                .filter(|l| !l.trim().is_empty())
                .map(str::to_owned)
                .collect()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound && missing_is_empty => {
                Ok(Vec::new())
            }
            Err(e) => Err(io(file, e)),
        }
    }

    /// Replaces the queue file with `lines`, or removes it if there are none. The caller
    /// holds the queue lock.
    fn write_lines(&self, file: &Path, lines: &[String]) -> ApiResult<()> {
        Writes::count(&self.writes.queue);
        if lines.is_empty() {
            return match fs::remove_file(file) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(io(file, e)),
                _ => Ok(()),
            };
        }
        let text: String = lines.iter().map(|l| format!("{l}\n")).collect();
        ryn_api::fs_temp::replace(file, text.as_bytes()).map_err(|e| io(file, e))
    }

    /// Removes the lines `sent` from the queue: changes that a flush sent. It compares the
    /// lines (each has its own mark) and does not count them: on a file system without
    /// locks, another process can have removed some of them and appended new ones.
    fn drop_sent(&self, file: &Path, sent: &[String]) -> ApiResult<()> {
        if sent.is_empty() {
            return Ok(());
        }
        let _guard = self.hold_queue(file);
        let mut lines = Self::lines(file, !self.app_folder_gone())?;
        let sent: HashSet<&String> = sent.iter().collect();
        lines.retain(|line| !sent.contains(line));
        self.write_lines(file, &lines)
    }
}

/// True if `filter` chooses `row`, by the facets that a row has.
fn chosen(row: &BookRow, filter: &Filter) -> bool {
    let any_of = |chosen: Vec<&str>, values: &[String]| {
        chosen.is_empty() || values.iter().any(|value| chosen.contains(&value.as_str()))
    };
    let series = row.series.as_ref().map(|series| &series.name);
    (!filter.highlighted || row.highlights > 0 || row.notes > 0)
        && (!filter.smart_shelves.is_empty() || any_of(filter.chosen_shelves(), &row.shelves))
        && any_of(filter.chosen_authors(), &row.authors)
        && any_of(
            filter.language.as_deref().into_iter().collect(),
            &row.languages,
        )
        && (filter.series.is_none() || filter.series.as_ref() == series)
        && filter
            .kind
            .is_none_or(|kind| kind == BookKind::of(&row.formats))
}

/// The value of a row that a [`SortKey`] compares.
#[derive(PartialEq, PartialOrd)]
enum SortValue {
    Time(Timestamp),
    Number(f32),
    Text(String),
}

/// `rows` in the order of `query`, as the library sorts its list (`list_sql` of
/// `ryn_store::cache`).
fn sorted(rows: Vec<BookRow>, query: &BookQuery) -> Vec<BookRow> {
    let value = |row: &BookRow| match query.sort {
        SortKey::DateAdded => Some(SortValue::Time(row.date_added)),
        SortKey::Recent => Some(SortValue::Time(
            row.last_read
                .map_or(row.date_added, |read| read.max(row.date_added)),
        )),
        SortKey::LastRead => row.last_read.map(SortValue::Time),
        SortKey::Rating => row.rating.map(|rating| SortValue::Number(rating.into())),
        SortKey::PercentRead => row.percent_read.map(SortValue::Number),
        SortKey::Title => Some(SortValue::Text(sort_title(&row.title))),
        SortKey::Author => row
            .authors
            .first()
            .and_then(|author| ryn_store::author_sort_key(author))
            .map(SortValue::Text),
    };
    let reading_first = query.sort == SortKey::LastRead && query.descending;
    let mut keyed: Vec<_> = rows
        .into_iter()
        .map(|row| {
            let reading = row.status == Some(ReadingStatus::CurrentlyReading);
            let value = value(&row);
            let group = (reading_first && !reading, value.is_none());
            (group, value, sort_title(&row.title), row)
        })
        .collect();
    keyed.sort_by(|a, b| {
        let by_value = a.1.partial_cmp(&b.1).unwrap_or(Ordering::Equal);
        let by_value = if query.descending {
            by_value.reverse()
        } else {
            by_value
        };
        a.0.cmp(&b.0)
            .then(by_value)
            .then_with(|| a.2.cmp(&b.2))
            .then(a.3.id.cmp(&b.3.id))
    });
    keyed.into_iter().map(|(.., row)| row).collect()
}

/// The folder of the images of the kept EPUB of `detail` in the book folder `dir`: named
/// by the content hashes of the EPUB files.
fn images_dir(dir: &Path, detail: &BookDetail) -> PathBuf {
    let key = ryn_hash::sha256_hex(epub_hashes(detail).join(" ").as_bytes());
    dir.join(format!("images-{}", &key[..16]))
}

fn epub_hashes(detail: &BookDetail) -> Vec<&str> {
    let mut hashes: Vec<&str> = detail
        .files
        .iter()
        .filter(|f| f.format == ryn_api::Format::Epub)
        .map(|f| f.content_hash.as_str())
        .collect();
    hashes.sort_unstable();
    hashes
}

/// True if the server refused a queued change for good: the book or the highlight is
/// gone, the level of this Mac does not allow the change, or the change is not valid.
/// Such a change leaves the queue. Any other error keeps it for the next flush.
fn refuses(error: &ApiError) -> bool {
    matches!(
        error.kind,
        ErrorKind::NotFound | ErrorKind::Forbidden | ErrorKind::Invalid
    )
}

/// Sends `change` with its `mark`, with the IDs of the highlights that this Mac made
/// offline mapped to the IDs of the server (`id_of`). The server applies each mark once:
/// a change whose answer was lost and that goes again changes nothing
/// ([`ryn_api::calls::OfflineCalls::send_queued`]).
fn send(
    backend: &dyn Backend,
    change: &Queued,
    mark: &str,
    id_of: &dyn Fn(&str) -> String,
) -> ApiResult<Option<String>> {
    let mut change = change.clone();
    let made = match &mut change {
        // The same ID each time: a highlight that goes again is the same highlight.
        Queued::Highlight { annotation, .. } => Some(annotation.id.clone()),
        Queued::Update { id, .. } | Queued::Delete { id, .. } => {
            *id = id_of(id);
            None
        }
        _ => None,
    };
    backend.send_queued(mark, &change).map(|()| made)
}

fn tree_size(dir: &Path) -> u64 {
    fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| match entry.metadata() {
            Ok(meta) if meta.is_dir() => tree_size(&entry.path()),
            Ok(meta) => meta.len(),
            Err(_) => 0,
        })
        .sum()
}

fn made_now(mut annotation: Annotation) -> Annotation {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64);
    annotation.created = Some(ryn_api::Timestamp(now));
    annotation.modified = Some(ryn_api::Timestamp(now));
    annotation
}

/// A highlight of the copy of a book, as the server would make it.
fn build_highlight(
    doc: &ReaderDoc,
    hash: &str,
    new: &NewHighlight,
    id: String,
) -> ApiResult<Annotation> {
    let index = new.chapter as usize;
    let path = doc
        .chapters()
        .get(index)
        .cloned()
        // Not UI text: an error for developers: the reader asks only for a chapter of the book.
        .ok_or_else(|| ApiError::invalid(format!("the book has no chapter {index}")))?;
    let chapter = doc
        .chapter_text(index)
        // Not UI text: an error for developers: each chapter has text.
        .ok_or_else(|| ApiError::invalid(format!("chapter {index} has no text")))?;
    let (mut start, mut end) = (new.start as usize, new.end as usize);
    if start >= end || end > chapter.len() {
        // Not UI text: an error for developers: the reader makes no empty highlight.
        return Err(ApiError::invalid("the selection has no text"));
    }
    let selected: Vec<char> = chapter.slice(start..end).chars().collect();
    let leading = selected.iter().take_while(|c| **c == ' ').count();
    let trailing = selected.iter().rev().take_while(|c| **c == ' ').count();
    if leading == selected.len() {
        // Not UI text: the same error.
        return Err(ApiError::invalid("the selection has no text"));
    }
    start += leading;
    end -= trailing;
    // The shown text, as the server stores it (`make_highlight` of `ryn-reading`).
    let text = chapter.shown_slice(start..end);
    if text.is_empty() {
        // Not UI text: the same error.
        return Err(ApiError::invalid("the selection has no text"));
    }
    let note = new.note.clone().filter(|n| !n.trim().is_empty());
    let (context, location) = match doc.capture(index, start..end) {
        Some((c, l)) => (Some(c), Some(l)),
        None => (None, None),
    };
    Ok(Annotation {
        id,
        source: SOURCE_MAC.to_owned(),
        kind: if note.is_some() {
            AnnotationKind::Note
        } else {
            AnnotationKind::Highlight
        },
        color: new.color,
        text,
        note,
        chapter_title: doc.chapter_title(index, start as u32),
        chapter_index: Some(index as u32),
        chapter_progress: start as f32 / chapter.len().max(1) as f32,
        created: None,
        modified: None,
        context,
        anchor: Some(ryn_formats::make_anchor(&path, chapter, start..end, hash)),
        location,
        page: None,
    })
}

#[cfg(test)]
#[path = "offline_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "offline_queue_faults_tests.rs"]
mod offline_queue_faults_tests;

#[cfg(test)]
#[path = "offline_folders_stay_below_the_app_folder_tests.rs"]
mod offline_folders_stay_below_the_app_folder_tests;

#[cfg(test)]
#[path = "offline_flush_keeps_what_the_server_could_not_store_tests.rs"]
mod flush_keeps_what_the_server_could_not_store_tests;

#[cfg(test)]
#[path = "offline_two_processes_keep_each_change_tests.rs"]
mod two_processes_keep_each_change_tests;
