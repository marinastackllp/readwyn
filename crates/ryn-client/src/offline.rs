//! The app and `readwyn-cli` use these files at the same time: `queue.lock` guards each use of
//! `queue.jsonl`, `flush.lock` a whole flush, and `copies.lock` the details and the EPUB of each copy.

use ryn_text::text;
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use parking_lot::{Mutex, MutexGuard};
pub use ryn_api::Queued;
use ryn_api::fault::Fault;
use ryn_api::queue::{add_highlight, apply_change};
use ryn_api::{
    Annotation, AnnotationKind, ApiError, ApiResult, Backend, BookDetail, BookId, BookKind,
    BookMatch, BookQuery, BookRow, BookSearch, Bookmark, ChangedNote, ErrorKind, Facets, FileInfo,
    Filter, HighlightChange, LibraryId, LibraryInfo, MatchContext, NewHighlight, OfflineBooks,
    PendingChanges, PlacedHighlight, ReaderBook, ReadingPosition, ReadingStatus, RenderChapter,
    SOURCE_MAC, SortKey, Timestamp, WaitingNote, word_key,
};
use ryn_reader::ReaderDoc;
use ryn_reading::search::{contexts_in_doc, search_doc};
use ryn_store::cache::{search_fold, sort_title};
use serde::{Deserialize, Serialize};

use crate::saved_fields::SavedField;
use crate::sent_notes::SentNotes;

/// Below `KEPT_MARKS` (`crates/ryn-core/src/queued.rs`): the server must still have the mark of
/// each change that can go again.
const BATCH: usize = 64;

#[derive(Deserialize)]
struct Mark {
    n: String,
}

/// Gives the ID of a new highlight, and the note of a changed one.
type Sender<'a> =
    dyn Fn(&Queued, &str, &dyn Fn(&str) -> String) -> ApiResult<(Option<String>, ChangedNote)> + 'a;

struct OpenCopy {
    library: LibraryId,
    book: BookId,
    for_reader: bool,
    doc: ReaderDoc,
    file: PathBuf,
    hash: String,
    group: Vec<String>,
    annotations: Vec<Annotation>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenReading {
    pub comic: bool,
    pub private: bool,
    pub chapter_lengths: Vec<u32>,
}

struct Reading {
    opened: OpenReading,
    /// The folder with the copy of the reader. The app can show another server at the close.
    server: Option<PathBuf>,
}

/// The time of the last write and the length of each file of the details of a book.
type Written = [Option<(SystemTime, u64)>; 2];

/// A page turn of another process counts too, and its open counts as an answer.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PlaceChanges {
    turns: u64,
    opens: u64,
    answers: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct CopyPlace {
    #[serde(flatten)]
    position: ReadingPosition,
    /// The ID of the last page turn. An answer of the library keeps it, so another process sees
    /// which of the two changed the file.
    turn: Option<String>,
}

enum CopyIn {
    Absent,
    /// The folder can hold a whole copy that the user kept: this is no reason to delete or mark it.
    Unread,
    Whole(PathBuf),
}

impl CopyIn {
    fn may_be_there(&self) -> bool {
        !matches!(self, CopyIn::Absent)
    }
}

#[derive(Default)]
struct CopyState {
    /// The count of the changes that the copies of the book got, also from another process.
    changes: u64,
    /// The last save of each field, with the count of `changes` after it.
    saved: Vec<(u64, SavedField)>,
    /// The files as this process last wrote or saw them. [`Offline::copy_state`] finds the write of
    /// another process with it.
    written: Written,
    /// This process read the details of the library, and the files took them and each later change.
    has_details: bool,
    /// The same three for the reading place. A page turn must not make a read of the details old.
    place_changes: PlaceChanges,
    place: Option<CopyPlace>,
    has_place: bool,
}

impl CopyState {
    /// `read` as it is after the saves that it can be older than. Another computer can have changed
    /// each other field.
    fn with_later_saves(&self, read: &BookDetail, seen: u64) -> BookDetail {
        let mut detail = read.clone();
        for (_, saved) in self.saved.iter().filter(|(at, _)| *at > seen) {
            saved.put_in(&mut detail);
        }
        detail
    }
}

type CopyStates = HashMap<(LibraryId, BookId), CopyState>;

/// The bytes of a file. `None`: no file.
type Content = Option<Vec<u8>>;

/// The change that a file of a copy did not take, for example on a full disk.
struct Unwritten {
    /// The file at the failed write. Another content is a later write of another process.
    over: Content,
    new: Content,
}

pub struct Offline {
    root: PathBuf,
    server: Mutex<Option<PathBuf>>,
    open: Mutex<Option<OpenCopy>>,
    queue: Mutex<()>,
    flushing: Mutex<()>,
    /// Each write of the details or the reading place of a copy holds it.
    details: Mutex<CopyStates>,
    unwritten: Mutex<HashMap<PathBuf, Unwritten>>,
    writes: Writes,
    closed: Mutex<HashSet<(LibraryId, BookId)>>,
    reading: Mutex<HashMap<(LibraryId, BookId), Reading>>,
    reopen: Mutex<HashSet<(LibraryId, BookId)>>,
    lost: Mutex<Option<(Queued, String)>>,
    pub(crate) sent_notes: SentNotes,
}

struct OpenDoc {
    detail: BookDetail,
    file: PathBuf,
    doc: Result<ReaderDoc, ryn_formats::FormatError>,
}

struct QueueLock<'a> {
    // `None` if the file system gives no lock: the step goes on with the lock of this process only.
    _file: Option<fs::File>,
    _threads: MutexGuard<'a, ()>,
}

#[derive(Default)]
struct Writes {
    queue: std::sync::atomic::AtomicUsize,
    rows: std::sync::atomic::AtomicUsize,
}

impl Writes {
    fn count(counter: &std::sync::atomic::AtomicUsize) {
        counter.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
}

fn io(path: &Path, error: std::io::Error) -> ApiError {
    ryn_api::fault::io_error(path, &error)
}

fn temp_folders(dir: &Path) -> Vec<PathBuf> {
    let mut folders = vec![dir.to_owned()];
    for library in subfolders(dir) {
        folders.push(library.join("details"));
        folders.extend(subfolders(&library.join("books")));
        folders.push(library);
    }
    folders
}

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

fn first_unsent(lines: &[String], sent_file: &Path) -> usize {
    let last_sent = fs::read_to_string(sent_file).ok();
    last_sent
        .and_then(|sent| {
            let sent = Some(sent.trim().to_owned());
            lines.iter().position(|line| mark_of(line) == sent)
        })
        .map_or(0, |at| at + 1)
}

fn mark_of(line: &str) -> Option<String> {
    serde_json::from_str::<Mark>(line).ok().map(|mark| mark.n)
}

fn to_json(value: &impl Serialize) -> ApiResult<Vec<u8>> {
    serde_json::to_vec(value).map_err(|e| ApiError::other(e.to_string()))
}

fn read_json<T: for<'de> Deserialize<'de>>(path: &Path) -> Option<T> {
    serde_json::from_slice(&fs::read(path).ok()?).ok()
}

impl Offline {
    pub fn new(root: PathBuf) -> Offline {
        Offline {
            root,
            server: Mutex::new(None),
            open: Mutex::new(None),
            queue: Mutex::new(()),
            flushing: Mutex::new(()),
            details: Mutex::default(),
            unwritten: Mutex::default(),
            writes: Writes::default(),
            closed: Mutex::new(HashSet::new()),
            reading: Mutex::new(HashMap::new()),
            reopen: Mutex::new(HashSet::new()),
            lost: Mutex::new(None),
            sent_notes: SentNotes::default(),
        }
    }

    /// Another process can remove an EPUB that the details on the disk do not name.
    fn hold_copies(&self) -> (MutexGuard<'_, CopyStates>, Option<fs::File>) {
        let states = self.details.lock();
        let file = ryn_api::fs_temp::hold_lock(&self.copies_lock());
        (states, file)
    }

    fn copies_lock(&self) -> PathBuf {
        self.root.join("copies.lock")
    }

    pub(crate) fn folder_of(&self, server: &str) -> PathBuf {
        self.root.join(ryn_api::id_folder_name(server))
    }

    pub fn set_server(&self, server: Option<&str>) {
        let dir = server.map(|server| self.folder_of(server));
        if let Some(dir) = &dir {
            for folder in temp_folders(dir) {
                ryn_api::fs_temp::sweep(&folder);
            }
        }
        *self.server.lock() = dir;
        *self.open.lock() = None;
    }

    pub fn sweep_all(&self) {
        let _writing = self.details.lock();
        // The start of the app does not wait for another process: the next start sweeps too.
        let files = ryn_api::fs_temp::hold_free_lock(&self.copies_lock());
        for dir in subfolders(&self.root) {
            for folder in temp_folders(&dir) {
                ryn_api::fs_temp::sweep(&folder);
            }
            if files.is_none() {
                continue;
            }
            for library in subfolders(&dir) {
                for book in subfolders(&library.join("books")) {
                    remove_unnamed_epubs(&book);
                }
            }
        }
    }

    fn app_folder_gone(&self) -> bool {
        self.root
            .parent()
            .is_some_and(|app_folder| !app_folder.as_os_str().is_empty() && !app_folder.is_dir())
    }

    fn make_folder(&self, dir: &Path) -> ApiResult<()> {
        if self.app_folder_gone() {
            return Err(Fault::FolderGone.error());
        }
        let app_folder = self.root.parent().filter(|app| !app.as_os_str().is_empty());
        let levels = folders_below(app_folder, dir);
        ryn_api::fs_temp::make_folders(dir, levels).map_err(|error| {
            if error.kind() == std::io::ErrorKind::NotFound {
                Fault::FolderGone.error()
            } else {
                io(dir, error)
            }
        })
    }

    fn write_json(&self, path: &Path, value: &impl Serialize) -> ApiResult<()> {
        self.write_bytes(path, &to_json(value)?)
    }

    fn write_bytes(&self, path: &Path, bytes: &[u8]) -> ApiResult<()> {
        let parent = path.parent().unwrap_or(self.root.as_path());
        if fs::read(path).is_ok_and(|old| old == bytes) {
            return Ok(());
        }
        self.make_folder(parent)?;
        ryn_api::fs_temp::replace(path, bytes).map_err(|e| io(path, e))
    }

    /// A file on a disk that left is an error, not `None`.
    fn on_disk(&self, file: &Path) -> std::io::Result<Content> {
        match fs::read(file) {
            Err(error)
                if error.kind() == std::io::ErrorKind::NotFound && !self.app_folder_gone() =>
            {
                Ok(None)
            }
            read => read.map(Some),
        }
    }

    /// Each read of the details or the reading place of a copy.
    fn read_file<T: for<'de> Deserialize<'de>>(&self, file: &Path) -> Option<T> {
        let on_disk = self.on_disk(file).ok()?;
        let content = match self.unwritten.lock().get(file) {
            Some(unwritten) if unwritten.over == on_disk => unwritten.new.clone(),
            _ => on_disk,
        };
        serde_json::from_slice(&content?).ok()
    }

    /// Each write of the details or the reading place of a copy.
    fn write_file(&self, file: &Path, new: Option<&impl Serialize>) -> ApiResult<()> {
        let new = new.map(to_json).transpose()?;
        let over = self.on_disk(file);
        let written = self.put(file, new.as_deref());
        let mut unwritten = self.unwritten.lock();
        if written.is_ok() {
            unwritten.remove(file);
        } else if let Ok(over) = over {
            unwritten.insert(file.to_owned(), Unwritten { over, new });
        }
        written
    }

    fn put(&self, file: &Path, content: Option<&[u8]>) -> ApiResult<()> {
        if let Some(bytes) = content {
            return self.write_bytes(file, bytes);
        }
        match ryn_api::fs_retry::remove_file(file) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(io(file, error)),
            _ => Ok(()),
        }
    }

    /// Without a wait between two calls, a full disk gets one try after the other.
    pub fn write_unwritten(&self) {
        let _writing = self.hold_copies();
        self.unwritten.lock().retain(|file, unwritten| {
            let Ok(on_disk) = self.on_disk(file) else {
                return true;
            };
            on_disk == unwritten.over && self.put(file, unwritten.new.as_deref()).is_err()
        });
    }

    fn dir(&self) -> Option<PathBuf> {
        if let Some(kept) = crate::chosen_server::kept() {
            return kept.offline;
        }
        self.server.lock().clone()
    }

    fn library_dir(&self, library: &LibraryId) -> Option<PathBuf> {
        Some(self.dir()?.join(ryn_api::id_folder_name(&library.0)))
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

    /// In the order of the IDs, so another sort of the list writes nothing.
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

    /// The filter by status does not apply: the window shows no status tabs while the server cannot
    /// be reached. A row has no genre, tag, or smart shelf.
    pub fn rows(&self, library: &LibraryId, query: &BookQuery) -> Option<Vec<BookRow>> {
        Some(sorted(self.chosen_rows(library, &query.filter)?, query))
    }

    fn chosen_rows(&self, library: &LibraryId, filter: &Filter) -> Option<Vec<BookRow>> {
        let dir = self.library_dir(library)?;
        let mut rows: Vec<BookRow> = read_json(&dir.join("rows.json")).or_else(|| {
            let rows: Vec<BookRow> = self
                .books(library)
                .into_iter()
                .filter_map(|b| self.detail(library, b))
                .map(|d| d.row)
                .collect();
            (!rows.is_empty()).then_some(rows)
        })?;
        self.count_queued_highlights(library, &mut rows);
        rows.retain(|row| chosen(row, filter));
        let words = ryn_search::loose::words(filter.text.as_deref().unwrap_or_default());
        if !words.is_empty() {
            rows.retain(|r| {
                let series = r.series.as_ref().map_or("", |s| s.name.as_str());
                let text = search_fold(&format!("{} {} {series}", r.title, r.authors.join(" ")));
                ryn_search::loose::has_words(&text, &words)
            });
        }
        Some(rows)
    }

    pub fn facets(&self, library: &LibraryId) -> Facets {
        self.facets_for(library, &Filter::default())
    }

    pub fn facets_for(&self, library: &LibraryId, filter: &Filter) -> Facets {
        let rows = self.chosen_rows(library, filter).unwrap_or_default();
        Facets {
            total: u32::try_from(rows.len()).unwrap_or(u32::MAX),
            ..Facets::default()
        }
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

    /// A copy with an older EPUB takes only the notes and the bookmarks: the next keep replaces the
    /// other details together with the EPUB.
    pub fn remember_detail(&self, library: &LibraryId, (detail, seen): (&BookDetail, u64)) {
        let book = detail.row.id;
        let (mut copies, _files) = self.hold_copies();
        let copy = self.copy_state(&mut copies, library, book);
        let is_older = copy.changes != seen;
        let detail = &copy.with_later_saves(detail, seen);
        let [kept, screen] = self.detail_files(library, book).map(|file| {
            let old: Option<BookDetail> = file.as_ref().and_then(|file| self.read_file(file));
            (file, old)
        });
        let write = |file: Option<PathBuf>, detail: &BookDetail| {
            file.is_some_and(|file| self.write_file(&file, Some(detail)).is_ok())
        };
        let known = screen.1.as_ref().or(kept.1.as_ref());
        let is_screen_written = write(screen.0, &with_known(detail, is_older, known));
        let is_kept_written = match kept {
            (file, Some(old)) => {
                let new = with_known(detail, is_older, Some(&old));
                copy.has_place &= !reading_changed(&old, &new);
                if epub_hashes(&old.files) == epub_hashes(&detail.files) {
                    write(file, &new)
                } else {
                    write(file, &with_notes_of(old, &new))
                }
            }
            (file, None) => file.is_some_and(|file| matches!(self.on_disk(&file), Ok(None))),
        };
        let is_whole = detail.guest_sees.is_none() && !is_older;
        copy.has_details = is_whole && is_kept_written && is_screen_written;
        // The copy of a comic holds no reading place.
        copy.has_place |= detail.is_comic();
        copy.written = self.written(library, book);
    }

    fn detail_files(&self, library: &LibraryId, book: BookId) -> [Option<PathBuf>; 2] {
        let kept = self.book_dir(library, book);
        let screen = self.screen_detail_file(library, book);
        [kept.map(|dir| dir.join("detail.json")), screen]
    }

    fn written(&self, library: &LibraryId, book: BookId) -> Written {
        self.detail_files(library, book).map(|file| {
            let meta = fs::metadata(file?).ok()?;
            Some((meta.modified().ok()?, meta.len()))
        })
    }

    fn place_file(&self, library: &LibraryId, book: BookId) -> Option<PathBuf> {
        Some(self.book_dir(library, book)?.join("position.json"))
    }

    /// Each use of the state of a copy starts here. Another process, a removed copy, and the folder
    /// of another server give other files: the copy is then not settled, and a read that runs is old.
    fn copy_state<'a>(
        &self,
        copies: &'a mut CopyStates,
        library: &LibraryId,
        book: BookId,
    ) -> &'a mut CopyState {
        let written = self.written(library, book);
        let copy = copies.entry((library.clone(), book)).or_default();
        if copy.written != written {
            copy.written = written;
            copy.changes += 1;
            copy.has_details = false;
            copy.has_place = false;
        }
        let place = self.copy_place(library, book);
        if copy.place != place {
            let turn_of = |place: &Option<CopyPlace>| place.as_ref()?.turn.clone();
            let turn = turn_of(&place);
            if turn.is_some() && turn != turn_of(&copy.place) {
                copy.place_changes.turns += 1;
            } else {
                copy.place_changes.answers += 1;
            }
            copy.place = place;
            copy.has_place = false;
        }
        copy
    }

    /// The copies whose files can have older details or an older reading place than the library: a
    /// write failed, or this process did not read them yet. An earlier process could not write down
    /// its fault.
    pub fn unsettled_copies(&self) -> Vec<(LibraryId, BookId)> {
        let libraries = self.libraries().unwrap_or_default();
        let mut copies: Vec<_> = libraries
            .into_iter()
            .flat_map(|library| {
                let books = self.copies_of(&library.id);
                books
                    .into_iter()
                    .map(move |book| (library.id.clone(), book))
            })
            .collect();
        let mut states = self.details.lock();
        copies.retain(|(library, book)| {
            let copy = self.copy_state(&mut states, library, *book);
            !copy.has_details || !(copy.has_place || self.is_reading(library, *book))
        });
        copies
    }

    /// Take it before a read from the server, and give it with what the read gave: a change that
    /// comes during the read stays in the copy.
    pub fn changes_of(&self, library: &LibraryId, book: BookId) -> u64 {
        let mut copies = self.details.lock();
        self.copy_state(&mut copies, library, book).changes
    }

    fn screen_detail_file(&self, library: &LibraryId, book: BookId) -> Option<PathBuf> {
        let details = self.library_dir(library)?.join("details");
        Some(details.join(format!("{}.json", book.0)))
    }

    pub fn copy_detail(&self, library: &LibraryId, book: BookId) -> Option<BookDetail> {
        let dir = self.book_dir(library, book)?;
        let detail: BookDetail = self.read_file(&dir.join("detail.json"))?;
        let epub = epub_file(&dir, &detail.files);
        epub.is_file().then_some(detail)
    }

    pub fn detail(&self, library: &LibraryId, book: BookId) -> Option<BookDetail> {
        self.read_file(&self.screen_detail_file(library, book)?)
    }

    pub fn row(&self, library: &LibraryId, book: BookId) -> Option<BookRow> {
        self.detail(library, book)
            .map(|detail| detail.row)
            .or_else(|| {
                let rows: Vec<BookRow> = read_json(&self.library_dir(library)?.join("rows.json"))?;
                rows.into_iter().find(|row| row.id == book)
            })
    }

    pub fn detail_with_queue(&self, library: &LibraryId, book: BookId) -> Option<BookDetail> {
        let mut detail = self.detail(library, book)?;
        detail.annotations =
            self.with_queued(library, book, std::mem::take(&mut detail.annotations));
        detail.bookmarks =
            self.bookmarks_with_queued(library, book, std::mem::take(&mut detail.bookmarks));
        Some(detail)
    }

    /// `for_reader`: the copy goes with the reader, and a reader that closed gets none.
    pub fn keep_book(
        &self,
        library: &LibraryId,
        (detail, seen): (&BookDetail, u64),
        file: &Path,
        for_reader: bool,
    ) -> ApiResult<()> {
        let server = self
            .dir()
            .ok_or_else(|| ApiError::invalid(text!("client-books-always-available")))?;
        crate::chosen_server::with_offline(server, || {
            if self.keep_files(library, (detail, seen), None, for_reader)? {
                return Ok(());
            }
            // Without the hold of the state: the copy of a large file is slow, and a page turn waits
            // for the hold.
            let new_epub = self.copy_epub(library, file)?;
            let kept = self.keep_files(library, (detail, seen), Some(&new_epub), for_reader);
            let _ = ryn_api::fs_retry::remove_file(&new_epub);
            kept.map(drop)
        })
    }

    /// Not in the folder of the book: the close of a reader can remove that folder.
    fn copy_epub(&self, library: &LibraryId, file: &Path) -> ApiResult<PathBuf> {
        let dir = self
            .library_dir(library)
            .ok_or_else(|| ApiError::invalid(text!("client-books-always-available")))?;
        self.make_folder(&dir)?;
        // Not UI text: the name of a temporary file.
        let temp = dir.join(ryn_api::fs_temp::temporary_name("book.epub"));
        let copied = fs::copy(file, &temp)
            // A sync needs a handle that can write (Windows: `FlushFileBuffers`).
            .and_then(|_| fs::OpenOptions::new().write(true).open(&temp))
            .and_then(|copy| copy.sync_all());
        if let Err(error) = copied {
            let _ = ryn_api::fs_retry::remove_file(&temp);
            return Err(io(&temp, error));
        }
        Ok(temp)
    }

    /// It decides and writes under one hold of the state: the user can keep the book, and its reader
    /// can close, before and after it. `false`: it wrote nothing, because the copy needs `new_epub`.
    fn keep_files(
        &self,
        library: &LibraryId,
        (detail, seen): (&BookDetail, u64),
        new_epub: Option<&Path>,
        for_reader: bool,
    ) -> ApiResult<bool> {
        let book = detail.row.id;
        let dir = self
            .book_dir(library, book)
            .ok_or_else(|| ApiError::invalid(text!("client-books-always-available")))?;
        let marker = dir.join("for-reader");
        let (mut copies, _files) = self.hold_copies();
        let kept = copy_in(&dir).may_be_there() && !marker.exists();
        if for_reader && !kept && !self.is_reading(library, book) {
            return Ok(true);
        }
        let epub = epub_file(&dir, &detail.files);
        let needs_epub = !epub.is_file();
        if needs_epub && new_epub.is_none() {
            return Ok(false);
        }
        self.make_folder(&dir)?;
        // The marker goes before the details: a copy without the marker counts as a kept book.
        if for_reader && !kept {
            fs::write(&marker, b"").map_err(|e| io(&dir, e))?;
        }
        if needs_epub && let Some(new_epub) = new_epub {
            ryn_api::fs_retry::rename(new_epub, &epub).map_err(|e| io(&epub, e))?;
            ryn_api::fs_temp::sync_folder_checked(&dir).map_err(|e| io(&dir, e))?;
        }
        let copy = self.copy_state(&mut copies, library, book);
        let is_older = copy.changes != seen;
        let detail = &copy.with_later_saves(detail, seen);
        let is_whole = detail.guest_sees.is_none() && !is_older;
        let known = self.detail(library, book);
        let detail = &with_known(detail, is_older, known.as_ref());
        copy.has_details = false;
        // Not `write_file`: another process removes an EPUB that only details in memory name.
        let written = self.put(&dir.join("detail.json"), Some(&to_json(detail)?));
        // The images of the old EPUB stay: a document of it may be open. The next open of the copy
        // removes them.
        remove_unnamed_epubs(&dir);
        written?;
        if !for_reader || kept {
            self.put(&marker, None)?;
        }
        let screen = self.screen_detail_file(library, book);
        let is_written = screen.is_some_and(|file| self.write_file(&file, Some(detail)).is_ok());
        copy.has_details = is_whole && is_written;
        copy.written = self.written(library, book);
        Ok(true)
    }

    /// Its waiting changes go with it: they must not make its folder again.
    fn remove_copy(&self, dir: &Path, is_removed: impl Fn() -> bool) -> ApiResult<()> {
        let _writing = self.hold_copies();
        if !is_removed() {
            return Ok(());
        }
        // The folder goes file by file: an end after the removal of the marker would leave a kept book.
        for epub in epubs_in(dir) {
            self.put(&epub, None)?;
        }
        match ryn_api::fs_retry::remove_dir_all(dir) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
                return Err(io(dir, error));
            }
            _ => {}
        }
        self.unwritten
            .lock()
            .retain(|file, _| !file.starts_with(dir));
        Ok(())
    }

    pub fn forget_book(&self, library: &LibraryId, book: BookId) -> ApiResult<()> {
        if let Some(dir) = self.book_dir(library, book) {
            self.remove_copy(&dir, || true)?;
        }
        Ok(())
    }

    fn forget_reader_copy(&self, library: &LibraryId, book: BookId) {
        if let Some(dir) = self.book_dir(library, book) {
            let _ = self.remove_copy(&dir, || dir.join("for-reader").exists());
        }
    }

    pub fn books(&self, library: &LibraryId) -> Vec<BookId> {
        let mut books = self.copies_of(library);
        books.retain(|book| {
            let dir = self.book_dir(library, *book);
            dir.is_some_and(|dir| !dir.join("for-reader").exists())
        });
        books
    }

    /// Also the copies for an open reader.
    fn copies_of(&self, library: &LibraryId) -> Vec<BookId> {
        let Some(dir) = self.library_dir(library) else {
            return Vec::new();
        };
        let mut books: Vec<BookId> = fs::read_dir(dir.join("books"))
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| copy_in(&e.path()).may_be_there())
            .filter_map(|e| e.file_name().to_str()?.parse().ok().map(BookId))
            .collect();
        books.sort();
        books
    }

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
            .filter(|dir| copy_in(dir).may_be_there() && !dir.join("for-reader").exists())
            .collect()
    }

    pub fn kept_storage(&self) -> OfflineBooks {
        let dirs = self.kept_dirs();
        OfflineBooks {
            books: dirs.len() as u32,
            bytes: dirs.iter().map(|dir| tree_size(dir)).sum(),
        }
    }

    pub fn forget_all_kept(&self) -> ApiResult<()> {
        for dir in self.kept_dirs() {
            self.remove_copy(&dir, || true)?;
        }
        Ok(())
    }

    pub fn book_file(&self, library: &LibraryId, book: BookId) -> Option<PathBuf> {
        match copy_in(&self.book_dir(library, book)?) {
            CopyIn::Whole(epub) => Some(epub),
            CopyIn::Absent | CopyIn::Unread => None,
        }
    }

    /// Each page turn asks this, so it does not read the details, which can be large.
    fn may_have_copy(&self, library: &LibraryId, book: BookId) -> bool {
        let dir = self.book_dir(library, book);
        dir.is_some_and(|dir| dir.join("detail.json").is_file())
    }

    fn open_doc(&self, library: &LibraryId, book: BookId) -> Option<OpenDoc> {
        let dir = self.book_dir(library, book)?;
        let open = || {
            let detail = self.copy_detail(library, book)?;
            let file = epub_file(&dir, &detail.files);
            let doc = ReaderDoc::open(&file, &images_dir(&dir, &detail));
            Some(OpenDoc { detail, file, doc })
        };
        // Without the hold at first: the open of a large book is slow, and a page turn waits for it.
        let opened = open().filter(|open| open.doc.is_ok());
        if opened.is_some() || !self.may_have_copy(library, book) {
            return opened;
        }
        let _writing = self.hold_copies();
        open()
    }

    pub fn open_reader(&self, library: &LibraryId, book: BookId) -> ApiResult<ReaderBook> {
        let reader = self.open_copy_as(library, book, true)?;
        let _ = self.close_on_server(library, book);
        Ok(reader)
    }

    /// Without a reader. The copy stays open for the next calls, for example a search, but it takes
    /// no place of a reader: neither the open copy of any book, nor a book that is open from its
    /// library.
    pub fn open_copy(&self, library: &LibraryId, book: BookId) -> ApiResult<ReaderBook> {
        self.open_copy_as(library, book, false)
    }

    fn open_copy_as(
        &self,
        library: &LibraryId,
        book: BookId,
        for_reader: bool,
    ) -> ApiResult<ReaderBook> {
        let unavailable = || ApiError::new(ErrorKind::Network, text!("client-not-offline"));
        let dir = self.book_dir(library, book).ok_or_else(unavailable)?;
        let OpenDoc { detail, file, doc } = self.open_doc(library, book).ok_or_else(unavailable)?;
        let doc = doc.map_err(|e| ryn_core::copy_file_error(&file, e))?;
        let images = images_dir(&dir, &detail);
        let hash = reading_hash(&detail);
        let group = detail
            .file_group_hashes()
            .into_iter()
            .map(str::to_owned)
            .collect();
        // A copy that was made while a page turn waits has no `position.json`.
        let position = self
            .queued_position(library, book)
            .or_else(|| self.place(library, book));
        let mut reader = ReaderBook {
            opened_from_device: None,
            book,
            title: detail.row.title.clone(),
            chapters: doc.chapters().to_vec(),
            chapter_lengths: doc.chapter_lengths(),
            toc: doc.toc().to_vec(),
            position,
            language: detail
                .row
                .languages
                .first()
                .map(|code| doc.language(code.clone())),
            bookmarks: Vec::new(),
        };
        reader.set_bookmarks(self.bookmarks_with_queued(library, book, detail.bookmarks.clone()));
        let annotations = self.with_queued(library, book, detail.annotations.clone());
        let mut open = self.open.lock();
        let server = self.server.lock().clone();
        let is_left = server.is_none_or(|server| !dir.starts_with(server));
        // The later changes of a reader would go into the queue of the new server.
        if for_reader && is_left {
            return Err(unavailable());
        }
        let has_reader = open.as_ref().is_some_and(|open| open.for_reader);
        if !for_reader && (is_left || has_reader || self.is_reading(library, book)) {
            return Ok(reader);
        }
        *open = Some(OpenCopy {
            library: library.clone(),
            book,
            for_reader,
            doc,
            file: file.clone(),
            hash,
            group,
            annotations,
        });
        drop(open);
        // Only after *open closed the document of the older EPUB.
        for entry in fs::read_dir(&dir).into_iter().flatten().flatten() {
            let path = entry.path();
            let name = entry.file_name();
            if name.to_string_lossy().starts_with("images") && path != images {
                let _ = ryn_api::fs_retry::remove_dir_all(&path);
            }
        }
        Ok(reader)
    }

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
        self.in_open_copy(library, book, |open| {
            if index as usize >= open.doc.chapters().len() {
                return Err(ApiError::not_found(format!(
                    // Not UI text: an error for developers: the reader asks only for a chapter of the book.
                    "the book has no chapter {index}"
                )));
            }
            let mut chapter = open
                .doc
                .chapter(index as usize)
                .map_err(|e| ryn_core::copy_file_error(&open.file, e))?;
            let group: Vec<&str> = open.group.iter().map(String::as_str).collect();
            chapter.highlights =
                open.doc
                    .place_highlights(index as usize, &group, &open.annotations);
            Ok(chapter)
        })
    }

    fn update_open_note(&self, library: &LibraryId, book: BookId, id: &str, changed: &ChangedNote) {
        let detail = self.detail_with_queue(library, book);
        let note = detail.and_then(|detail| note_in(&detail.annotations, id));
        let note = note.unwrap_or_else(|| changed.now.clone());
        if let Some(open) = self.open.lock().as_mut()
            && (&open.library, open.book) == (library, book)
            && let Some(a) = open.annotations.iter_mut().find(|a| a.id == id)
        {
            a.kind = AnnotationKind::of_note(note.as_deref());
            a.note = note;
        }
    }

    fn in_open_copy<T>(
        &self,
        library: &LibraryId,
        book: BookId,
        read: impl FnOnce(&OpenCopy) -> ApiResult<T>,
    ) -> ApiResult<T> {
        let open = self.open.lock();
        let open = open
            .as_ref()
            .filter(|o| o.library == *library && o.book == book)
            .ok_or_else(|| ApiError::not_found(text!("client-book-not-open")))?;
        read(open)
    }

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

    pub fn search_book(
        &self,
        library: &LibraryId,
        book: BookId,
        query: &str,
    ) -> ApiResult<BookSearch> {
        self.in_open_copy(library, book, |open| Ok(search_doc(&open.doc, query)))
    }

    pub fn match_contexts(
        &self,
        library: &LibraryId,
        book: BookId,
        matches: &[BookMatch],
    ) -> ApiResult<Vec<MatchContext>> {
        self.in_open_copy(library, book, |open| contexts_in_doc(&open.doc, matches))
    }

    fn queue_file(&self) -> Option<PathBuf> {
        Some(self.dir()?.join("queue.jsonl"))
    }

    fn hold_queue(&self, file: &Path) -> QueueLock<'_> {
        let threads = self.queue.lock();
        QueueLock {
            _file: ryn_api::fs_temp::hold_lock(&file.with_file_name("queue.lock")),
            _threads: threads,
        }
    }

    /// Take it before [`Offline::hold_queue`], never after it.
    fn hold_flush(&self, file: &Path) -> QueueLock<'_> {
        let threads = self.flushing.lock();
        QueueLock {
            _file: ryn_api::fs_temp::hold_lock(&file.with_file_name("flush.lock")),
            _threads: threads,
        }
    }

    pub fn push(&self, change: &Queued) -> ApiResult<()> {
        self.push_all(std::slice::from_ref(change))
    }

    pub fn new_mark() -> String {
        uuid::Uuid::new_v4().simple().to_string()
    }

    /// The server may have applied `change` before the network error: with the same `mark`, the
    /// flush does not apply it again.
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
        if let Err(error) = ryn_api::fs_temp::append_lines(&file, line) {
            if new {
                let _ = ryn_api::fs_retry::remove_file(&file);
            }
            return Err(io(&file, error));
        }
        if new && let Err(error) = ryn_api::fs_temp::sync_folder_checked(parent) {
            let _ = ryn_api::fs_retry::remove_file(&file);
            return Err(io(parent, error));
        }
        Ok(())
    }

    pub fn has_queued(&self) -> bool {
        self.queue_file()
            .and_then(|file| fs::metadata(file).ok())
            .is_some_and(|meta| meta.len() > 0)
    }

    pub fn queued(&self) -> Vec<Queued> {
        self.read_queued().unwrap_or_default()
    }

    pub fn read_queued(&self) -> ApiResult<Vec<Queued>> {
        let Some(file) = self.queue_file() else {
            return Ok(Vec::new());
        };
        let _guard = self.hold_queue(&file);
        let lines = Self::lines(&file, !self.app_folder_gone())?;
        Ok(changes_of(&lines))
    }

    /// Without the sent changes that a flush did not remove from the queue yet.
    pub fn read_waiting(&self) -> ApiResult<Vec<Queued>> {
        let (Some(file), Some(sent_file)) = (self.queue_file(), self.sent_file()) else {
            return Ok(Vec::new());
        };
        let _guard = self.hold_queue(&file);
        let lines = Self::lines(&file, !self.app_folder_gone())?;
        Ok(changes_of(&lines[first_unsent(&lines, &sent_file)..]))
    }

    pub fn pending(&self) -> PendingChanges {
        self.read_pending().unwrap_or_default()
    }

    pub fn read_pending(&self) -> ApiResult<PendingChanges> {
        let mut books = HashSet::new();
        let mut highlights = HashSet::new();
        let mut made_here = HashSet::new();
        let mut bookmarks = HashSet::new();
        let mut new_marks = HashSet::new();
        let mut words = HashSet::new();
        for change in self.read_waiting()? {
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

    pub fn waiting_word_keys(&self) -> HashSet<String> {
        self.read_waiting()
            .unwrap_or_default()
            .into_iter()
            .filter_map(|change| match change {
                Queued::Word { term, .. } => Some(word_key(&term)),
                _ => None,
            })
            .collect()
    }

    pub fn queue_position(
        &self,
        library: &LibraryId,
        book: BookId,
        position: &ReadingPosition,
    ) -> ApiResult<()> {
        // Held until the queue has the page turn: a question in between would not see that it waits,
        // and the queue can go before the answer comes.
        let mut copies = self.details.lock();
        let copy = self.copy_state(&mut copies, library, book);
        self.turn_page(copy, library, book, position);
        self.close_on_server(library, book)?;
        self.push(&Queued::Position {
            library: library.clone(),
            book,
            position: position.clone(),
            at: Some(ryn_api::Timestamp::now()),
        })
    }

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

    pub fn queue_close(&self, library: &LibraryId, book: BookId) -> ApiResult<()> {
        self.closed.lock().insert((library.clone(), book));
        self.push(&Queued::Close {
            library: library.clone(),
            book,
        })
    }

    /// The user sees the place of the open. Only a page turn is newer than it.
    pub fn opened_on_server(
        &self,
        library: &LibraryId,
        book: BookId,
        reading: OpenReading,
        place: Option<(&ReadingPosition, PlaceChanges)>,
    ) {
        // One hold: an older answer in between would replace the place of the open.
        let mut copies = self.details.lock();
        let copy = self.copy_state(&mut copies, library, book);
        if let Some((position, seen)) = place {
            let seen = PlaceChanges {
                opens: copy.place_changes.opens,
                ..seen
            };
            self.take_answer(copy, library, book, (Some(position), seen));
        }
        copy.place_changes.opens += 1;
        let key = (library.clone(), book);
        self.closed.lock().remove(&key);
        self.reopen.lock().remove(&key);
        let reading = Reading {
            opened: reading,
            server: self.dir(),
        };
        self.reading.lock().insert(key, reading);
        // The page turns of this reader go to the library, not to the queue of an open copy.
        self.open
            .lock()
            .take_if(|open| !open.for_reader && (&open.library, open.book) == (library, book));
    }

    pub fn wants_reopen(&self) -> bool {
        !self.reopen.lock().is_empty()
    }

    /// The copy goes last: after the removal, the thread that copies the book must see that no reader
    /// has it.
    pub fn reader_closed(&self, library: &LibraryId, book: BookId) {
        let key = (library.clone(), book);
        let reading = self.reading.lock().remove(&key);
        self.reopen.lock().remove(&key);
        let forget = || self.forget_reader_copy(library, book);
        match reading.and_then(|reading| reading.server) {
            Some(server) => crate::chosen_server::with_offline(server, forget),
            None => forget(),
        }
    }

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

    pub fn remember_position(&self, library: &LibraryId, book: BookId, position: &ReadingPosition) {
        let mut copies = self.details.lock();
        if self.may_have_copy(library, book) {
            let copy = self.copy_state(&mut copies, library, book);
            copy.has_place = self.turn_page(copy, library, book, position);
        }
    }

    fn turn_page(
        &self,
        copy: &mut CopyState,
        library: &LibraryId,
        book: BookId,
        position: &ReadingPosition,
    ) -> bool {
        copy.place_changes.turns += 1;
        let place = CopyPlace {
            position: position.clone(),
            turn: Some(Offline::new_mark()),
        };
        self.write_place(copy, library, book, Some(place))
    }

    fn keep_answer(
        &self,
        copy: &mut CopyState,
        library: &LibraryId,
        book: BookId,
        position: Option<&ReadingPosition>,
    ) -> bool {
        copy.place_changes.answers += 1;
        let turn = copy.place.as_ref().and_then(|place| place.turn.clone());
        let place = position
            .cloned()
            .map(|position| CopyPlace { position, turn });
        self.write_place(copy, library, book, place)
    }

    /// The library did not say if it has a newer place than `position`.
    pub fn remember_first_position(
        &self,
        library: &LibraryId,
        book: BookId,
        position: &ReadingPosition,
    ) {
        let mut copies = self.details.lock();
        let copy = self.copy_state(&mut copies, library, book);
        if self.may_have_copy(library, book) && copy.place.is_none() {
            self.keep_answer(copy, library, book, Some(position));
        }
    }

    /// The caller sets `has_place` if the library has `place` too.
    fn write_place(
        &self,
        copy: &mut CopyState,
        library: &LibraryId,
        book: BookId,
        place: Option<CopyPlace>,
    ) -> bool {
        let Some(file) = self.place_file(library, book) else {
            return false;
        };
        let is_written = self.write_file(&file, place.as_ref()).is_ok();
        copy.place = self.copy_place(library, book);
        copy.has_place &= is_written;
        is_written
    }

    pub fn place(&self, library: &LibraryId, book: BookId) -> Option<ReadingPosition> {
        Some(self.copy_place(library, book)?.position)
    }

    fn copy_place(&self, library: &LibraryId, book: BookId) -> Option<CopyPlace> {
        self.read_file(&self.place_file(library, book)?)
    }

    /// The reading place of the copy can be older than that of the library. While the book is open,
    /// its reader moves the place.
    pub fn needs_place(&self, library: &LibraryId, book: BookId) -> bool {
        let mut copies = self.details.lock();
        self.may_have_copy(library, book)
            && !self.is_reading(library, book)
            && !self.copy_state(&mut copies, library, book).has_place
    }

    /// As [`Offline::changes_of`], for the reading place. `None`: a page turn waits, and an answer of
    /// the library can be older, also if the queue goes before the answer comes.
    pub fn place_changes_of(&self, library: &LibraryId, book: BookId) -> Option<PlaceChanges> {
        let mut copies = self.details.lock();
        let changes = self.copy_state(&mut copies, library, book).place_changes;
        (!self.page_waits(library, book)).then_some(changes)
    }

    /// A queue that does not read can hold a page turn.
    fn page_waits(&self, library: &LibraryId, book: BookId) -> bool {
        self.read_queued().map_or(true, |queued| {
            queued.iter().any(|change| {
                matches!(change, Queued::Position { .. }) && change.book() == (library, book)
            })
        })
    }

    /// `None` for the position: a finished book, which opens at the start.
    /// `seen`: nothing, if a page turn, also of another process, or an open came after it.
    pub fn remember_server_position(
        &self,
        library: &LibraryId,
        book: BookId,
        (position, seen): (Option<&ReadingPosition>, PlaceChanges),
    ) {
        let mut copies = self.details.lock();
        let copy = self.copy_state(&mut copies, library, book);
        self.take_answer(copy, library, book, (position, seen));
    }

    fn take_answer(
        &self,
        copy: &mut CopyState,
        library: &LibraryId,
        book: BookId,
        (position, seen): (Option<&ReadingPosition>, PlaceChanges),
    ) {
        if !self.may_have_copy(library, book) {
            return;
        }
        let now = copy.place_changes;
        let is_old = (now.turns, now.opens) != (seen.turns, seen.opens);
        if is_old || self.page_waits(library, book) {
            copy.has_place = false;
            return;
        }
        // Nothing gives the order of two answers whose calls ran at the same time: if they differ,
        // the copy takes the last one and is read again.
        let kept = copy.place.as_ref().map(|place| &place.position);
        let is_newest = now == seen || (copy.has_place && kept == position);
        copy.has_place = self.keep_answer(copy, library, book, position) && is_newest;
    }

    fn is_reading(&self, library: &LibraryId, book: BookId) -> bool {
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

    pub fn queue_status(
        &self,
        library: &LibraryId,
        book: BookId,
        status: Option<ReadingStatus>,
    ) -> ApiResult<()> {
        self.queue_statuses(library, &[book], status)
    }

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
        let (mut copies, _files) = self.hold_copies();
        for &book in books {
            let copy = self.copy_state(&mut copies, library, book);
            self.change_files(copy, library, book, |detail| detail.row.status = status);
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
            at: Some(ryn_api::Timestamp::now()),
        })
    }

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
        self.push(&highlight_change(library, book, new, &annotation))?;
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
    ) -> ApiResult<ChangedNote> {
        let before = self.note_of(library, book, id).flatten();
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
        let mut changed = change.changed(before);
        self.update_open_note(library, book, id, &changed);
        if let Some(now) = self.note_of(library, book, id) {
            changed.now = now;
        }
        Ok(changed)
    }

    /// `None`: this computer has no copy of the highlight.
    fn note_of(&self, library: &LibraryId, book: BookId, id: &str) -> Option<Option<String>> {
        let open = self.in_open_copy(library, book, |open| Ok(open.annotations.clone()));
        let annotations = open.ok().or_else(|| {
            let detail = self.detail_with_queue(library, book)?;
            Some(detail.annotations)
        })?;
        note_in(&annotations, id)
    }

    /// It changes nothing if the server has the `mark` already.
    pub fn send_update(
        &self,
        backend: &dyn Backend,
        mark: &str,
        change: &Queued,
    ) -> ApiResult<ChangedNote> {
        let send = |change: &Queued| Ok(((), backend.send_queued(mark, change)?));
        let ((), note) = self.sent_notes.make(change, send)?;
        self.keep_sent(change, &note);
        Ok(note)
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

    /// The copy can hold an older EPUB than the one that the reader shows: a place in one is no
    /// place in the other.
    fn copy_as_shown(&self, library: &LibraryId, book: BookId) -> Option<(ReaderDoc, BookDetail)> {
        let key = (library.clone(), book);
        let shown = self.reading.lock().get(&key)?.opened.clone();
        let OpenDoc { detail, doc, .. } = self.open_doc(library, book)?;
        let doc = doc.ok()?;
        (doc.chapter_lengths() == shown.chapter_lengths).then_some((doc, detail))
    }

    pub fn made_bookmark(
        &self,
        library: &LibraryId,
        book: BookId,
        position: &ReadingPosition,
    ) -> Option<Bookmark> {
        let id = uuid::Uuid::new_v4().hyphenated().to_string();
        let created = ryn_api::Timestamp::now();
        let comic = self
            .reading
            .lock()
            .get(&(library.clone(), book))
            .is_some_and(|reading| reading.opened.comic);
        if comic {
            return Some(Bookmark {
                id,
                position: position.clone(),
                title: None,
                text: String::new(),
                created,
            });
        }
        let (doc, _) = self.copy_as_shown(library, book)?;
        doc.bookmark(position, id, created)
    }

    pub fn made_highlight(
        &self,
        library: &LibraryId,
        book: BookId,
        new: &NewHighlight,
    ) -> Option<Annotation> {
        let (doc, detail) = self.copy_as_shown(library, book)?;
        let id = uuid::Uuid::new_v4().hyphenated().to_string();
        let mut made = made_now(build_highlight(&doc, &reading_hash(&detail), new, id).ok()?);
        made.page = made
            .location
            .as_ref()
            .map(|l| ryn_core::reading::page_number(l, detail.page_count));
        Some(made)
    }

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

    fn with_queued(
        &self,
        library: &LibraryId,
        book: BookId,
        mut annotations: Vec<Annotation>,
    ) -> Vec<Annotation> {
        self.take_queue(library, book, &mut annotations);
        annotations
    }

    /// As the library will take the queue. Gives what the client then knows of the sent notes.
    fn take_queue(
        &self,
        library: &LibraryId,
        book: BookId,
        annotations: &mut Vec<Annotation>,
    ) -> SentNotes {
        let notes = self.sent_notes.copy();
        let waiting = self.read_waiting().unwrap_or_default();
        for change in waiting.iter().filter(|c| c.book() == (library, book)) {
            let _ = notes.make(change, |change| {
                let note = |annotations: &[Annotation]| match change {
                    Queued::Update { id, .. } => note_in(annotations, id).flatten(),
                    _ => None,
                };
                let before = note(annotations);
                change.apply_to_highlights(annotations);
                let now = note(annotations);
                Ok(((), ChangedNote { before, now }))
            });
        }
        notes
    }

    /// The `note` waited for its library: the user typed it after the changes of the queue.
    pub fn follow(&self, note: &mut WaitingNote) {
        let Some(id) = note.highlight.clone() else {
            return;
        };
        let detail = self.detail(&note.library, note.book);
        let mut annotations = detail.map_or_else(Vec::new, |detail| detail.annotations);
        let notes = self.take_queue(&note.library, note.book, &mut annotations);
        let mut update = Queued::Update {
            library: note.library.clone(),
            book: note.book,
            id,
            change: note.change(),
        };
        notes.follow(&mut update);
        if let Queued::Update { change, .. } = update {
            note.joined = change.joined;
        }
    }

    pub fn keep_sent(&self, change: &Queued, note: &ChangedNote) {
        if !change.changes_highlights_or_bookmarks() {
            return;
        }
        let (library, book) = change.book();
        self.change_details(library, book, None, |detail| {
            change.apply_to_highlights(&mut detail.annotations);
            if let Queued::Update { id, .. } = change
                && let Some(a) = detail.annotations.iter_mut().find(|a| a.id == *id)
            {
                a.note.clone_from(&note.now);
                a.kind = AnnotationKind::of_note(a.note.as_deref());
            }
            change.apply_to_bookmarks(&mut detail.bookmarks);
        });
    }

    pub(crate) fn keep_saved(&self, library: &LibraryId, book: BookId, saved: SavedField) {
        let (mut copies, _files) = self.hold_copies();
        let copy = self.copy_state(&mut copies, library, book);
        copy.changes += 1;
        // The library can open the book at another place now, and no later read shows the change.
        let moves = std::cell::Cell::new(false);
        self.change_files(copy, library, book, |detail| {
            let before = detail.row.clone();
            saved.put_in(detail);
            moves.set(moves.get() || row_reading_changed(&before, &detail.row));
        });
        copy.has_place &= !moves.get();
        copy.saved.retain(|(_, old)| !old.is_same_field(&saved));
        copy.saved.push((copy.changes, saved));
    }

    pub fn keep_sent_highlight(&self, library: &LibraryId, book: BookId, annotation: &Annotation) {
        self.change_details(library, book, None, |detail| {
            add_highlight(&mut detail.annotations, annotation)
        });
    }

    /// The page shows the notes of a chapter: the copy must not have older ones.
    pub fn remember_notes(
        &self,
        library: &LibraryId,
        book: BookId,
        (shown, seen): (&[PlacedHighlight], u64),
    ) {
        let now = |a: &Annotation| {
            let shown = shown.iter().find(|shown| shown.id == a.id)?;
            (shown.note != a.note || shown.color != a.color).then_some(shown)
        };
        let Some(detail) = self.detail(library, book) else {
            return;
        };
        let notes = &detail.annotations;
        if shown.iter().any(|new| notes.iter().all(|a| a.id != new.id)) {
            // Another computer made it: only a read of the details gives it to the copy.
            let mut copies = self.details.lock();
            self.copy_state(&mut copies, library, book).has_details = false;
        }
        if !notes.iter().any(|a| now(a).is_some()) {
            return;
        }
        self.change_details(library, book, Some(seen), |detail| {
            for a in &mut detail.annotations {
                if let Some(shown) = now(a) {
                    a.note.clone_from(&shown.note);
                    a.color = shown.color;
                    a.kind = AnnotationKind::of_note(a.note.as_deref());
                }
            }
        });
    }

    /// `seen`: nothing, if the copies got a later change. The library can then have a newer note.
    fn change_details(
        &self,
        library: &LibraryId,
        book: BookId,
        seen: Option<u64>,
        change: impl Fn(&mut BookDetail),
    ) {
        let (mut copies, _files) = self.hold_copies();
        let copy = self.copy_state(&mut copies, library, book);
        if seen.is_some_and(|seen| seen != copy.changes) {
            copy.has_details = false;
            return;
        }
        copy.changes += 1;
        self.change_files(copy, library, book, change);
    }

    fn change_files(
        &self,
        copy: &mut CopyState,
        library: &LibraryId,
        book: BookId,
        change: impl Fn(&mut BookDetail),
    ) {
        for file in self.detail_files(library, book).into_iter().flatten() {
            let is_changed = match self.read_file::<BookDetail>(&file) {
                Some(mut detail) => {
                    change(&mut detail);
                    self.write_file(&file, Some(&detail)).is_ok()
                }
                None => matches!(self.on_disk(&file), Ok(None)),
            };
            copy.has_details &= is_changed;
        }
        copy.written = self.written(library, book);
    }

    /// The books that open again have no server: only the server of now can open them.
    pub(crate) fn send_queue(&self, backend: &dyn Backend) -> ApiResult<()> {
        self.flush_with(&|change, mark, id_of| send(backend, change, mark, id_of))
    }

    pub fn flush(&self, backend: &dyn Backend) -> ApiResult<()> {
        self.send_queue(backend)?;
        // The reading starts again on the server, so the time after the reconnect counts and the
        // gap does not.
        // A book stays in `reopen` until it opened: a second drop right after the flush must not
        // lose it.
        let reopen: Vec<(LibraryId, BookId)> = self.reopen.lock().iter().cloned().collect();
        for (library, book) in reopen {
            let key = (library.clone(), book);
            let reading = self.reading.lock().get(&key).map(|r| r.opened.clone());
            let Some(OpenReading { comic, private, .. }) = reading else {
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
                Err(error) if error.kind != ErrorKind::Network => {
                    self.reopen.lock().remove(&key);
                }
                Err(_) => {}
            }
        }
        Ok(())
    }

    /// In a file: `readwyn-cli` can send the queue, and the app names the refused books.
    fn refused_file(&self) -> Option<PathBuf> {
        Some(self.dir()?.join("refused.jsonl"))
    }

    /// Only the changes that `settle_refused` gave to its `keep`: a flush can add others at any
    /// time, and their texts are in no other file yet.
    pub fn take_refused(&self) -> ApiResult<Vec<Refused>> {
        let Some(file) = self.refused_file().filter(|file| file.exists()) else {
            return Ok(Vec::new());
        };
        let _guard = self.hold_queue(&file);
        let (taken, left): (Vec<String>, Vec<String>) = Self::lines(&file, true)?
            .into_iter()
            .partition(|line| is_settled(line));
        if taken.is_empty() {
            return Ok(Vec::new());
        }
        self.write_lines(&file, &left)?;
        let taken = taken.iter();
        Ok(taken
            .filter_map(|line| serde_json::from_str(line).ok())
            .collect())
    }

    /// Gives `keep` each refused change one time. `keep` gives the marks of the changes that are in
    /// a note that this computer keeps. A change waits while its highlight has more changes in the
    /// queue: the later ones can belong to the same note.
    pub fn settle_refused(
        &self,
        keep: impl FnOnce(Vec<Marked>) -> ApiResult<HashSet<String>>,
    ) -> ApiResult<()> {
        let (Some(file), Some(queue_file), Some(sent_file)) =
            (self.refused_file(), self.queue_file(), self.sent_file())
        else {
            return Ok(());
        };
        if !file.exists() {
            return Ok(());
        }
        // One lock for the two files: no flush can move a change between the two reads.
        let _guard = self.hold_queue(&file);
        let queue = Self::lines(&queue_file, !self.app_folder_gone())?;
        let queue = changes_of(&queue[first_unsent(&queue, &sent_file)..]);
        let waiting: HashSet<&str> = queue.iter().filter_map(highlight_of).collect();
        let mut lines = Self::lines(&file, true)?;
        let mut new = Vec::new();
        for line in &mut lines {
            let Ok(Refused {
                change,
                in_note: None,
            }) = serde_json::from_str(line)
            else {
                continue;
            };
            if highlight_of(&change).is_none_or(|highlight| !waiting.contains(highlight)) {
                let mark = mark_of(line).unwrap_or_else(Offline::new_mark);
                new.push((line, Marked { mark, change }));
            }
        }
        if new.is_empty() {
            return Ok(());
        }
        let in_notes = keep(new.iter().map(|(_, change)| change.clone()).collect())?;
        for (line, Marked { mark, change }) in new {
            let mut value = serde_json::to_value(&Refused {
                change,
                in_note: Some(in_notes.contains(&mark)),
            })
            .map_err(|e| ApiError::other(e.to_string()))?;
            value["n"] = mark.into();
            *line = value.to_string();
        }
        self.write_lines(&file, &lines)
    }

    /// As the flush sends it.
    pub(crate) fn send_again(
        &self,
        backend: &dyn Backend,
        mark: &str,
        change: &Queued,
    ) -> ApiResult<()> {
        let send = |change: &Queued| send(backend, change, mark, &str::to_owned);
        let (_, note) = self.sent_notes.make(change, send)?;
        self.keep_sent(change, &note);
        Ok(())
    }

    fn flush_with(&self, send: &Sender) -> ApiResult<()> {
        let (Some(file), Some(ids_file), Some(sent_file), Some(refused_file)) = (
            self.queue_file(),
            self.ids_file(),
            self.sent_file(),
            self.refused_file(),
        ) else {
            return Ok(());
        };
        let _flushing = self.hold_flush(&file);
        let mut ids: HashMap<String, String> = read_json(&ids_file).unwrap_or_default();
        loop {
            let lines = {
                let _guard = self.hold_queue(&file);
                Self::lines(&file, !self.app_folder_gone())?
            };
            if lines.is_empty() {
                break;
            }
            let start = first_unsent(&lines, &sent_file);
            let mut dropped = 0;
            for (at, line) in lines.iter().enumerate().skip(start) {
                let mark = mark_of(line);
                let change: Option<Queued> = serde_json::from_str(line).ok();
                // An object that does not read is a change of a newer version of the app: it stays,
                // and the changes after it wait in order. A line that is no JSON is a part that a
                // stop left, and it goes.
                if change.is_none()
                    && serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(line)
                        .is_ok()
                {
                    self.drop_sent(&file, &lines[dropped..at])?;
                    return Err(ApiError::other(text!("client-queue-newer")));
                }
                let mut updated = None;
                if let Some(change) = &change
                    && !matches!(change, Queued::Highlight { local_id, .. }
                        if ids.contains_key(local_id))
                {
                    let id_of = |id: &str| ids.get(id).cloned().unwrap_or_else(|| id.to_owned());
                    let mark = mark.as_deref().unwrap_or_default();
                    let send = |change: &Queued| send(change, mark, &id_of);
                    let sent = self.sent_notes.make(change, send);
                    // Before the change leaves the queue: if the app stops first, the change goes
                    // again with the same result.
                    if let Ok((_, note)) = &sent {
                        self.keep_sent(change, note);
                        if let Queued::Update {
                            library, book, id, ..
                        } = change
                        {
                            updated = Some((library, *book, id, note.clone()));
                        }
                    }
                    match (sent, change) {
                        (Err(error), _) if error.kind == ErrorKind::Network => {
                            self.drop_sent(&file, &lines[dropped..at])?;
                            return Err(ApiError::new(
                                ErrorKind::Network,
                                text!("client-other-mac-unreachable"),
                            ));
                        }
                        (Err(error), _) if !refuses(&error) => {
                            self.drop_sent(&file, &lines[dropped..at])?;
                            return Err(error);
                        }
                        (Err(_), _) => {
                            let _guard = self.hold_queue(&file);
                            ryn_api::fs_temp::append_lines(
                                &refused_file,
                                format!("{line}\n").into_bytes(),
                            )
                            .map_err(|e| io(&refused_file, e))?;
                        }
                        (Ok((Some(server_id), _)), Queued::Highlight { local_id, .. }) => {
                            // Before the change leaves the queue: if the app stops first, the next
                            // flush skips the highlight.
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
                // A status that goes again after later changes is wrong, so each sent mark is
                // written. Without a sync, the write survives a stop of the app and stays fast.
                if let Some(mark) = mark {
                    let _guard = self.hold_queue(&file);
                    let _ = fs::write(&sent_file, mark);
                }
                if let Some((library, book, id, note)) = updated {
                    self.update_open_note(library, book, id, &note);
                }
                if at + 1 - dropped >= BATCH {
                    self.drop_sent(&file, &lines[dropped..=at])?;
                    dropped = at + 1;
                }
            }
            self.drop_sent(&file, &lines[dropped..])?;
        }
        let _ = ryn_api::fs_retry::remove_file(&sent_file);
        // An open copy can still name a highlight by its local ID.
        if !ids.is_empty() && self.open.lock().is_none() {
            let _ = ryn_api::fs_retry::remove_file(&ids_file);
        }
        Ok(())
    }

    fn ids_file(&self) -> Option<PathBuf> {
        Some(self.dir()?.join("ids.json"))
    }

    fn sent_file(&self) -> Option<PathBuf> {
        Some(self.dir()?.join("sent"))
    }

    /// The caller holds the queue lock. A stop can cut a line in the middle of a character: it must
    /// not hide the other lines.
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

    /// The caller holds the queue lock.
    fn write_lines(&self, file: &Path, lines: &[String]) -> ApiResult<()> {
        Writes::count(&self.writes.queue);
        if lines.is_empty() {
            return match ryn_api::fs_retry::remove_file(file) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(io(file, e)),
                _ => Ok(()),
            };
        }
        let text: String = lines.iter().map(|l| format!("{l}\n")).collect();
        ryn_api::fs_temp::replace(file, text.as_bytes()).map_err(|e| io(file, e))
    }

    /// Compares the lines and does not count them: on a file system without locks, another process
    /// can have changed the file.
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

/// A change that the server refused.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Refused {
    #[serde(flatten)]
    pub change: Queued,
    /// This computer keeps the change in a note. `None`: `settle_refused` did not get it yet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub in_note: Option<bool>,
}

/// The mark is the one of the queue, so a library that has the change does not apply it again.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Marked {
    pub mark: String,
    pub change: Queued,
}

pub(crate) fn highlight_of(change: &Queued) -> Option<&str> {
    match change {
        Queued::Highlight { local_id: id, .. }
        | Queued::Update { id, .. }
        | Queued::Delete { id, .. } => Some(id),
        _ => None,
    }
}

/// Also a line that is no JSON: a stop left a part of it. An object that does not read is a change
/// of a newer version of the app, and it stays.
fn is_settled(line: &str) -> bool {
    serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(line)
        .map_or(true, |line| line.contains_key("in_note"))
}

fn changes_of(lines: &[String]) -> Vec<Queued> {
    lines
        .iter()
        .filter_map(|line| serde_json::from_str(line).ok())
        .collect()
}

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

#[derive(PartialEq, PartialOrd)]
enum SortValue {
    Time(Timestamp),
    Number(f32),
    Text(String),
}

/// The same order as `list_sql` of `ryn_store::cache`.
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

fn reading_hash(detail: &BookDetail) -> String {
    detail
        .reading_epub()
        .map(|f| f.content_hash.clone())
        .unwrap_or_default()
}

fn epub_key(files: &[FileInfo]) -> String {
    let mut key = ryn_hash::sha256_hex(epub_hashes(files).join(" ").as_bytes());
    key.truncate(16);
    key
}

/// One folder for each EPUB: a document of the old EPUB can still be open and write its images.
fn images_dir(dir: &Path, detail: &BookDetail) -> PathBuf {
    dir.join(format!("images-{}", epub_key(&detail.files)))
}

/// One name for each EPUB: the write of `detail.json` alone replaces the one that the copy shows.
fn epub_file(dir: &Path, files: &[FileInfo]) -> PathBuf {
    dir.join(format!("book-{}.epub", epub_key(files)))
}

fn copy_in(dir: &Path) -> CopyIn {
    #[derive(Deserialize)]
    struct Files {
        files: Vec<FileInfo>,
    }
    let absent_or_unread = |error: std::io::Error| match error.kind() {
        std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory => CopyIn::Absent,
        _ => CopyIn::Unread,
    };
    let mut before = None;
    loop {
        let details = match fs::read(dir.join("detail.json")) {
            Ok(details) => details,
            Err(error) => return absent_or_unread(error),
        };
        let Ok(Files { files }) = serde_json::from_slice(&details) else {
            return CopyIn::Unread;
        };
        let epub = epub_file(dir, &files);
        match fs::metadata(&epub) {
            Ok(_) => return CopyIn::Whole(epub),
            // A newer copy of another process can remove the EPUB after the read of the details.
            Err(_) if before.as_ref() != Some(&details) => before = Some(details),
            Err(error) => return absent_or_unread(error),
        }
    }
}

fn epubs_in(dir: &Path) -> impl Iterator<Item = PathBuf> {
    let files = fs::read_dir(dir).into_iter().flatten().flatten();
    files
        .map(|file| file.path())
        .filter(|path| path.extension().is_some_and(|kind| kind == "epub"))
}

/// The caller holds the copies.
fn remove_unnamed_epubs(dir: &Path) {
    let named = match copy_in(dir) {
        CopyIn::Whole(epub) => Some(epub),
        CopyIn::Absent => None,
        CopyIn::Unread => return,
    };
    for epub in epubs_in(dir).filter(|epub| Some(epub) != named.as_ref()) {
        let _ = ryn_api::fs_retry::remove_file(&epub);
    }
}

pub(crate) fn row_reading_changed(kept: &BookRow, row: &BookRow) -> bool {
    kept.percent_read != row.percent_read
        || kept.last_read != row.last_read
        || kept.status != row.status
}

fn reading_changed(kept: &BookDetail, detail: &BookDetail) -> bool {
    row_reading_changed(&kept.row, &detail.row)
        || kept.time_spent_seconds != detail.time_spent_seconds
}

/// What a read does not hold replaces nothing. `is_older`: the copy got a change during the read.
fn with_known(read: &BookDetail, is_older: bool, known: Option<&BookDetail>) -> BookDetail {
    let mut detail = read.clone();
    let Some(known) = known else {
        return detail;
    };
    if is_older {
        detail.annotations.clone_from(&known.annotations);
        detail.bookmarks.clone_from(&known.bookmarks);
    }
    match read.guest_sees {
        Some(sees) => sees.with_known(detail, known),
        None => detail,
    }
}

/// A known highlight or bookmark keeps its place: the place of the library is one in the newer EPUB.
fn with_notes_of(mut copy: BookDetail, library: &BookDetail) -> BookDetail {
    let old = std::mem::take(&mut copy.annotations);
    let annotations = library.annotations.iter().map(|new| {
        let old = old.iter().find(|old| old.id == new.id);
        old.map_or_else(
            || new.clone(),
            |old| Annotation {
                note: new.note.clone(),
                color: new.color,
                kind: new.kind,
                modified: new.modified,
                ..old.clone()
            },
        )
    });
    copy.annotations = annotations.collect();
    let old = std::mem::take(&mut copy.bookmarks);
    let bookmarks = library.bookmarks.iter().map(|new| {
        let old = old.iter().find(|old| old.id == new.id);
        old.unwrap_or(new).clone()
    });
    copy.bookmarks = bookmarks.collect();
    copy
}

pub(crate) fn epub_hashes(files: &[FileInfo]) -> Vec<&str> {
    let mut hashes: Vec<&str> = files
        .iter()
        .filter(|f| f.format == ryn_api::Format::Epub)
        .map(|f| f.content_hash.as_str())
        .collect();
    hashes.sort_unstable();
    hashes
}

/// Any other error, for example a full disk of the server, keeps the change for the next flush.
pub(crate) fn refuses(error: &ApiError) -> bool {
    matches!(
        error.kind,
        ErrorKind::NotFound | ErrorKind::Forbidden | ErrorKind::Invalid
    )
}

fn send(
    backend: &dyn Backend,
    change: &Queued,
    mark: &str,
    id_of: &dyn Fn(&str) -> String,
) -> ApiResult<(Option<String>, ChangedNote)> {
    let mut change = change.clone();
    let made = match &mut change {
        Queued::Highlight { annotation, .. } => Some(annotation.id.clone()),
        Queued::Update { id, change, .. } => {
            *id = id_of(id);
            change.brings_back = true;
            None
        }
        Queued::Delete { id, .. } => {
            *id = id_of(id);
            None
        }
        _ => None,
    };
    let note = backend.send_queued(mark, &change)?;
    Ok((made, note))
}

fn note_in(annotations: &[Annotation], id: &str) -> Option<Option<String>> {
    let highlight = annotations.iter().find(|a| a.id == id)?;
    Some(highlight.note.clone())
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

pub fn highlight_change(
    library: &LibraryId,
    book: BookId,
    new: &NewHighlight,
    annotation: &Annotation,
) -> Queued {
    Queued::Highlight {
        library: library.clone(),
        book,
        local_id: annotation.id.clone(),
        highlight: new.clone(),
        annotation: Box::new(annotation.clone()),
    }
}

/// As `make_highlight` of `ryn-reading` makes it on the server.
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
    let (range, text) = chapter
        .highlighted(new.start as usize..new.end as usize)
        // Not UI text: an error for developers.
        .ok_or_else(|| ApiError::invalid("the selection has no text"))?;
    let note = new.note.clone().filter(|n| !n.trim().is_empty());
    let (context, location) = match doc.capture(index, range.clone()) {
        Some((c, l)) => (Some(c), Some(l)),
        None => (None, None),
    };
    Ok(Annotation {
        id,
        source: SOURCE_MAC.to_owned(),
        kind: AnnotationKind::of_note(note.as_deref()),
        color: new.color,
        text,
        note,
        chapter_title: doc.chapter_title(index, range.start as u32),
        chapter_index: Some(index as u32),
        chapter_progress: range.start as f32 / chapter.len().max(1) as f32,
        created: None,
        modified: None,
        context,
        anchor: Some(ryn_formats::make_anchor(
            &path,
            chapter,
            range.clone(),
            hash,
        )),
        location,
        page: None,
    })
}

#[cfg(test)]
#[path = "offline_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "offline_end_during_a_keep_tests.rs"]
mod end_during_a_keep_tests;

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
