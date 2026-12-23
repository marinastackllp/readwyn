//! One library on disk: the log, the blobs, and the SQLite cache.

use std::cmp;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use ryn_api::{BookId, CompactReport, Timestamp};

use crate::StoreError;
use crate::blob::{BlobRef, BlobStore, sync_dir, tempfile_in};
use crate::cache::{Cache, MAX_BOOK_ID};
use crate::event::Event;
use crate::log::{self, LogRecord, Rewrite, Segment, SegmentWriter, UnreadRecord};

/// The source of record timestamps.
pub trait Clock: Send + Sync {
    fn now(&self) -> Timestamp;
}

pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> Timestamp {
        Timestamp::now()
    }
}

/// A library store.
///
/// Write order for each change:
/// 1. Write the blob, if there is one ([`Store::put_blob_file`]).
/// 2. Take the write lock of SQLite ([`Cache::begin_write`]).
/// 3. Append the record and flush it to disk.
/// 4. Apply the record to SQLite in that write, and commit it. If that fails, the record
///    leaves the log again.
pub struct Store {
    data_dir: PathBuf,
    blobs: BlobStore,
    cache: Cache,
    writer: SegmentWriter,
    clock: Arc<dyn Clock>,
    /// The step before each append: see [`Store::set_before_append`].
    before_append: Option<BeforeAppend>,
    /// The version of the cache: see [`Store::version`].
    version: u64,
    /// The version of the genres and the tags: see [`Store::labels_version`].
    labels_version: u64,
    /// The books that the last versions changed: see [`Store::books_changed_since`].
    changes: Changes,
    /// True if a cache apply failed, or if records of a failed append may be in the log. The
    /// next append first applies from the log the records that the cache does not hold.
    cache_behind: bool,
    /// True from the start of a rebuild of the cache until it succeeds. The cache of a failed
    /// rebuild is whole, but it may not be the cache of this log, for example of a log that a
    /// compaction wrote. The next step that needs the log in the cache rebuilds it first.
    rebuild_due: bool,
    /// The commit of a compaction of this store that renamed its segments and then failed.
    /// The next compaction ends it first: the commit file of that one takes the place of its
    /// list of blobs.
    unfinished_compaction: Option<Commit>,
    /// The time of a compaction that finished: one that [`Store::compact_with`] did, or one
    /// whose process stopped after the commit point and that the open finished
    /// ([`finish_compaction`]). The core records it as the time of the compaction.
    finished_compaction: Option<Timestamp>,
    /// The highest book ID that books still to come keep: see [`Store::reserve_book_ids`].
    reserved_book_id: u64,
    #[cfg(test)]
    fail_next_apply: bool,
    #[cfg(test)]
    fail_next_rebuild: bool,
}

/// The step before each append of a store ([`Store::set_before_append`]). It gets the data
/// folder.
pub type BeforeAppend = fn(&Path) -> Result<(), StoreError>;

/// True if `event` can change the genres or the tags of a book, or which books there are.
fn changes_labels(event: &Event) -> bool {
    matches!(
        event,
        Event::BookAdded { .. }
            | Event::BookRemoved { .. }
            | Event::BooksMerged { .. }
            | Event::GenresSet { .. }
            | Event::TagsSet { .. }
            | Event::SectionChosen { .. }
    )
}

/// The books that the last versions of a store changed, newest last. A version whose
/// change can touch any book (a merge, a catch-up from the log, a rebuild) holds `None`.
#[derive(Default)]
struct Changes(std::collections::VecDeque<Change>);

/// The change from version `from` to version `to`: the store had each version in
/// between, if the change merged changes ([`Changes::push`]).
struct Change {
    from: u64,
    to: u64,
    books: Option<Vec<BookId>>,
}

/// The number of changes that [`Changes`] keeps. A reading writes a change of its book at
/// each stop on a page, and these changes merge ([`Changes::push`]): without the merge, a
/// reading of a few minutes filled the 64 changes, and the list after the close read
/// every row again (35 ms at 10,000 books in the macOS VM).
const KEPT_CHANGES: usize = 64;

impl Changes {
    /// Adds the change from `from` to `to`. A change merges into the change before it if
    /// that change ends at `from` and names the same books: each version inside the merged
    /// change still gives exactly the books that changed after it.
    fn push(&mut self, from: u64, to: u64, mut books: Option<Vec<BookId>>) {
        if let Some(books) = books.as_mut() {
            books.sort_unstable();
            books.dedup();
        }
        if let Some(last) = self.0.back_mut()
            && last.to == from
            && books.is_some()
            && last.books == books
        {
            last.to = to;
            return;
        }
        if self.0.len() == KEPT_CHANGES {
            self.0.pop_front();
        }
        self.0.push_back(Change { from, to, books });
    }

    /// The books that changed from `version` to `now`. The versions of a process only grow
    /// ([`next_version`]), so a version inside a merged change is between its ends.
    fn since(&self, version: u64, now: u64) -> Option<HashSet<BookId>> {
        let mut books = HashSet::new();
        if version == now {
            return Some(books);
        }
        let start = self
            .0
            .iter()
            .position(|c| c.from <= version && version < c.to)?;
        let mut at = self.0[start].from;
        for change in self.0.iter().skip(start) {
            if change.from != at {
                return None;
            }
            books.extend(change.books.as_ref()?);
            at = change.to;
        }
        (at == now).then_some(books)
    }
}

/// The books whose rows of the library list `events` can change: `None` if they can change
/// any row. A record without a book (a device, a word, a smart shelf) changes no row: the
/// rows hold no part of it.
fn changed_books(events: &[Event]) -> Option<Vec<BookId>> {
    let mut books = Vec::new();
    for event in events {
        match event {
            // A merge moves the lists of a book to another book.
            Event::BooksMerged { .. } => return None,
            _ => books.extend(event.book()),
        }
    }
    Some(books)
}

/// A version that no store of this process gave before.
fn next_version() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

impl Store {
    /// Opens a library. `person` is the person of the changes that this store writes. At
    /// startup the store applies all records that the cache has not applied. If the cache
    /// is missing or its schema changed, the store rebuilds it from the log.
    ///
    /// A folder that goes away:
    ///
    /// - If the log folder goes away while a library opens, and the cache applied more
    ///   records than the log holds, the open fails with the missing folder. The store does
    ///   not rebuild the cache from no log, so the cache keeps the books. When the folder is
    ///   back, the library opens whole.
    /// - If the data folder of a library goes away while the library opens, the open fails,
    ///   also with a new cache. A log folder that is gone reads as a log without records: the
    ///   library would open as a library without books, and a step on it would say that it
    ///   worked with nothing done.
    /// - The open makes the data folder of a new store. After that, the log and the blobs
    ///   make only their own folder (`log::make_folder`), never the library folder above it.
    ///   So a library whose folder goes away while the app runs never gets a new folder under
    ///   its old name: a change gives `fault-folder-gone`.
    /// - If another folder takes the place of the folder while the app runs (a restore from a
    ///   backup), the next change, new book ID, or compaction rebuilds the cache from the new
    ///   log first, and the next change goes into a new segment
    ///   ([`Store::catch_up_if_behind`]).
    pub fn open(
        data_dir: &Path,
        cache_path: &Path,
        clock: Arc<dyn Clock>,
        person: &str,
    ) -> Result<Store, StoreError> {
        // The open makes the folder of a new store. A store that is open never makes it again:
        // its log and its blobs make only their own folders (`log::make_folder`). The core
        // opens a library only if its folder is there.
        crate::log::make_folder(data_dir)?;
        // A compaction whose process stopped after its commit point ends first: its new
        // segments are temporary files that the sweep below would remove.
        let finished = finish_compaction(&data_dir.join("log"))?;
        // The temporary files of a step that stopped (a power loss, a kill) go: the library
        // file, and a segment (`ryn_api::fs_temp`). A blob that never got its name goes
        // with the sweep of the blobs ([`BlobStore::sweep`]), which the caller runs after the
        // open: the folder of the blobs of a large library is a long list.
        ryn_api::fs_temp::sweep(data_dir);
        ryn_api::fs_temp::sweep(&data_dir.join("log"));
        let log_root = data_dir.join("log");
        let (cache, fresh) = Cache::open(cache_path)?;
        #[cfg(test)]
        during_open::run();
        // One list of the log folder serves the writer and the catch-up: a synced folder
        // can hold 100,000 segments.
        let listing = log::list(&log_root)?;
        let writer = SegmentWriter::open_listed(&log_root, person, &listing)?;
        let version = next_version();
        let mut store = Store {
            data_dir: data_dir.to_owned(),
            blobs: BlobStore::new(data_dir.join("blobs")),
            cache,
            writer,
            clock,
            before_append: None,
            version,
            labels_version: version,
            changes: Changes::default(),
            cache_behind: false,
            rebuild_due: false,
            unfinished_compaction: None,
            finished_compaction: None,
            reserved_book_id: 0,
            #[cfg(test)]
            fail_next_apply: false,
            #[cfg(test)]
            fail_next_rebuild: false,
        };
        store.catch_up_listed(&listing.paths)?;
        drop(listing);
        if let Some(commit) = finished {
            store.rebuild_after_compaction(commit)?;
        }
        // The writer reads only the end of the newest segment. If the cache applied a
        // higher number, the log was restored under a newer cache, or an older segment
        // holds a record with a higher number. A rebuild gives the highest number that the
        // log holds, and the next record takes a number above it, so the cache never skips
        // a change.
        //
        // A fresh cache read the whole log in the catch-up, as a rebuild does, so it holds
        // the highest number already: a second read of a log of many segments would only
        // double the time of the open.
        let applied = store.cache.applied()?;
        if fresh {
            store.writer.continue_after(applied)?;
        } else if applied > store.writer.last_seq() {
            // A log that is gone is no log to rebuild from: the folder of the library went away
            // while it opened (a disk that left). The open fails, and the cache keeps what it
            // knows.
            store.rebuild_cache()?;
        }
        // A log folder that is gone reads as an empty log. If the folder of the library went
        // away while it opened (a disk that left, a folder that the user moved), the store
        // would open as a library without books, and a step would say that it worked with
        // nothing done. The open fails, and the next call opens the library when the folder
        // is back.
        if !data_dir.is_dir() {
            return Err(StoreError::io(
                &log_root,
                std::io::Error::from(std::io::ErrorKind::NotFound),
            ));
        }
        Ok(store)
    }

    /// Sets a step that each append runs first, with the data folder. If the step fails, the
    /// append fails with its error, and the log and the cache are as before.
    pub fn set_before_append(&mut self, step: BeforeAppend) {
        self.before_append = Some(step);
    }

    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    fn log_root(&self) -> PathBuf {
        self.data_dir.join("log")
    }

    pub fn blobs(&self) -> &BlobStore {
        &self.blobs
    }

    pub fn cache(&self) -> &Cache {
        &self.cache
    }

    /// The time of a compaction that finished, once: the time of its commit. The open finishes
    /// a compaction whose process stopped after the commit point ([`Store::open`]), and
    /// [`Store::compact_with`] finishes its own. So a record of the time at the next open (a
    /// commit file that stayed) gives the same time.
    pub fn take_finished_compaction(&mut self) -> Option<Timestamp> {
        self.finished_compaction.take()
    }

    pub fn now(&self) -> Timestamp {
        self.clock.now()
    }

    /// The version of the cache. Each change of the cache gives a new version, and so does
    /// each open of a store, so equal versions mean that the library did not change in
    /// between.
    pub fn version(&self) -> u64 {
        self.version
    }

    /// The version of the genres and the tags of the books: it changes with
    /// [`Store::version`] only if a record can change them, so reading a book keeps it.
    pub fn labels_version(&self) -> u64 {
        self.labels_version
    }

    /// The books whose rows of the library list (`Cache::list_books_scoped`) changed after
    /// `version`: their titles, lists, progress, counts, or removal. `None` if the store does
    /// not know: the change is too old, or it can change any book. A copy of the rows at
    /// `version` holds the rows of the current version once the rows of these books are
    /// read again.
    pub fn books_changed_since(&self, version: u64) -> Option<HashSet<BookId>> {
        self.changes.since(version, self.version)
    }

    /// Gives the cache a new version. `books` are the books that the change touched
    /// ([`Store::books_changed_since`]).
    fn new_version(&mut self, books: Option<Vec<BookId>>) {
        let from = self.version;
        self.version = next_version();
        self.changes.push(from, self.version, books);
    }

    /// The segment that this launch writes to. The file exists only after the first
    /// change.
    pub fn current_segment(&self) -> &Path {
        self.writer.segment_path()
    }

    /// A book ID that no book in the library uses, and that no book still to come keeps
    /// ([`Store::reserve_book_ids`]). An error if the library used the largest book ID that
    /// the cache can hold ([`MAX_BOOK_ID`]): the next ID would wrap and take the place of
    /// another book.
    pub fn next_book_id(&mut self) -> Result<BookId, StoreError> {
        self.highest_book_id()?
            .max(self.reserved_book_id)
            .checked_add(1)
            .filter(|&id| id <= MAX_BOOK_ID)
            .map(BookId)
            .ok_or_else(|| {
                StoreError::Invalid(format!(
                    // Not UI text: an error of the storage, for developers.
                    "the library used the largest book ID ({MAX_BOOK_ID})"
                ))
            })
    }

    /// The highest book ID that the library ever used ([`Cache::max_book_id`]). If the cache
    /// does not hold what the log holds, it takes the log first: else a new book could take
    /// the ID of a book that only the log holds, and replace that book.
    pub fn highest_book_id(&mut self) -> Result<u64, StoreError> {
        self.catch_up_if_behind()?;
        self.cache.max_book_id()
    }

    /// Keeps the book IDs up to `book` for books that come later with their own IDs: a
    /// calibre import keeps the book IDs of calibre and adds one book at a time, while
    /// "Add books" can run. [`Store::next_book_id`] gives a higher ID until the store
    /// closes.
    pub fn reserve_book_ids(&mut self, book: BookId) {
        self.reserved_book_id = self.reserved_book_id.max(book.0);
    }

    /// Step 1 of the write order: store a book file or cover.
    pub fn put_blob_file(&self, source: &Path, extension: &str) -> Result<BlobRef, StoreError> {
        self.blobs.put_file(source, extension)
    }

    pub fn put_blob_bytes(&self, bytes: &[u8], extension: &str) -> Result<BlobRef, StoreError> {
        self.blobs.put_bytes(bytes, extension)
    }

    /// Steps 2 to 4 of the write order: take the write lock of the cache, append the records
    /// and flush them, then apply them to the cache. The append is all or nothing: if it
    /// fails, the log and the cache are as before, or the error says that the change may have
    /// been saved and the cache holds what the log holds. The append refuses a record that
    /// names a blob that is not stored, and a record that is too long for the reader of the
    /// log ([`log::MAX_RECORD_BYTES`]).
    pub fn append(&mut self, events: Vec<Event>) -> Result<Vec<LogRecord>, StoreError> {
        if events.is_empty() {
            return Ok(Vec::new());
        }
        for event in &events {
            if let Some(book) = event.book().filter(|b| b.0 > MAX_BOOK_ID) {
                return Err(StoreError::Invalid(format!(
                    // Not UI text: an error of the storage, for developers.
                    "book ID {} is larger than the largest book ID ({MAX_BOOK_ID})",
                    book.0
                )));
            }
            for blob in event.blobs() {
                if !self.blobs.contains(blob) {
                    // A blob folder that went away is a fault of the computer, not a wrong
                    // record.
                    if !self.blobs.root().is_dir() {
                        return Err(StoreError::io(
                            self.blobs.root(),
                            std::io::Error::from(std::io::ErrorKind::NotFound),
                        ));
                    }
                    return Err(StoreError::Invalid(format!(
                        // Not UI text: an error of the storage, for developers.
                        "record refers to blob {blob}, which is not stored"
                    )));
                }
            }
        }
        if let Some(step) = self.before_append {
            step(&self.data_dir)?;
        }
        // Records that reached the log without the cache go to the cache first. If the cache
        // does not take them, the step fails while the log is as before.
        self.catch_up_if_behind()?;
        let ts = self.clock.now();
        // The write lock of the cache comes before the log: a cache that another program
        // holds or locks fails the step while the log is as before.
        let write = self.cache.begin_write()?;
        let records = match self.writer.append(ts, &events) {
            Ok(records) => records,
            Err(error) => {
                drop(write);
                // Some records of a failed append can stay in the log. The cache reads
                // them from there at once, as a rebuild would; if that fails too, the
                // next append tries again.
                if self.writer.take_unsure() {
                    self.cache_behind = self.catch_up().is_err();
                }
                return Err(error);
            }
        };
        // The same transaction records how far the cache holds the segment, so that a
        // later catch-up reads only the records after it.
        let mark = (
            self.writer.segment_name().to_owned(),
            self.writer.segment_len(),
        );
        #[cfg(test)]
        let applied = if std::mem::take(&mut self.fail_next_apply) {
            drop(write);
            Err(StoreError::Invalid(
                "injected failure before the cache apply".into(),
            ))
        } else {
            write.apply(&records, &[mark])
        };
        #[cfg(not(test))]
        let applied = write.apply(&records, &[mark]);
        let Err(error) = applied else {
            self.new_version(changed_books(&events));
            if events.iter().any(changes_labels) {
                self.labels_version = self.version;
            }
            return Ok(records);
        };
        // The cache did not take the records: they leave the log again, so that the step
        // changes nothing. A commit can fail after it reached the file, so the next append
        // compares the cache with the log first (`catch_up`), and rebuilds the cache if it
        // holds more than the log.
        self.cache_behind = true;
        if let Err(undo_error) = self.writer.undo_last_append() {
            // The records stay in the log and count. The cache reads them from there at once,
            // as after a failed append whose bytes stay; the error says that the change may
            // have been saved.
            self.writer.take_unsure();
            self.cache_behind = self.catch_up().is_err();
            return Err(undo_error);
        }
        Err(error)
    }

    /// Makes the cache hold what the log holds, if an earlier step left it without a part of
    /// the log or did not finish its rebuild, or if another log took the place of the log. An
    /// error if the folder of the library or of its log is gone.
    ///
    /// The open segment of the writer shows that the log is the same
    /// ([`SegmentWriter::reopen`]). Without one, the store compares the log with the cache
    /// ([`Store::cache_knows`]): before the first change of a launch, and after a compaction.
    /// A new library has no log folder before its first change.
    fn catch_up_if_behind(&mut self) -> Result<(), StoreError> {
        if !self.writer.reopen()? {
            let listing = log::list(&self.log_root())?;
            let same = self.writer.begins_after(&listing)
                && self.cache_knows(&listing.paths)?
                && self.data_dir.is_dir();
            if !same {
                // If the log is gone, the step fails here and the store stays as it is: when the
                // folder is back, the next step works.
                self.segments()?;
                self.writer.start_again(&listing)?;
                self.rebuild_due = true;
            }
        }
        if self.rebuild_due {
            self.rebuild_cache()?;
        } else if self.cache_behind {
            self.catch_up()?;
        }
        self.cache_behind = false;
        Ok(())
    }

    /// True if `paths`, the segments of the log, are the segments that the cache applied, each
    /// with the length that the cache applied. A segment that only grew counts as another one:
    /// a backup from before a compaction holds a longer segment with the same name.
    fn cache_knows(&self, paths: &[PathBuf]) -> Result<bool, StoreError> {
        let marked = self.cache.applied_segments()?;
        if paths.len() != marked.len() {
            return Ok(false);
        }
        for path in paths {
            let len = fs::symlink_metadata(path)
                .map_err(|e| StoreError::io(path, e))?
                .len();
            if marked.get(&file_name(path)) != Some(&len) {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Applies every record that the cache has not applied, in the order of `seq`. The
    /// cache knows the length up to which it applied each segment, and reads only the
    /// records after it. If such a record has a number that the cache applied, or if a
    /// segment is shorter than that length, the log changed under the cache (a restore,
    /// or a record that another program wrote): the store rebuilds the cache, so that it
    /// equals a rebuild from the log.
    fn catch_up(&mut self) -> Result<(), StoreError> {
        let paths = self.segments()?;
        self.catch_up_listed(&paths)
    }

    /// The segments of the log ([`plain_segments`]). An error if the log folder is gone: it is
    /// no log without records.
    fn segments(&self) -> Result<Vec<PathBuf>, StoreError> {
        let log_root = self.log_root();
        let paths = plain_segments(&log_root)?;
        if paths.is_empty() && !log_root.is_dir() {
            return Err(StoreError::io(
                &log_root,
                std::io::Error::from(std::io::ErrorKind::NotFound),
            ));
        }
        Ok(paths)
    }

    /// [`Store::catch_up`] with the segments of a list of the log folder that the caller
    /// made.
    fn catch_up_listed(&mut self, paths: &[PathBuf]) -> Result<(), StoreError> {
        let applied = self.cache.applied()?;
        let marked = self.cache.applied_segments()?;
        let mut unread: Vec<&Path> = Vec::new();
        let mut starts: Vec<u64> = Vec::new();
        for path in paths {
            let name = file_name(path);
            // A segment without a mark is read from its start: its length does not matter.
            let from = match marked.get(&name) {
                None => 0,
                Some(&mark) => {
                    let len = fs::symlink_metadata(path)
                        .map_err(|e| StoreError::io(path, e))?
                        .len();
                    match mark.cmp(&len) {
                        cmp::Ordering::Less => mark,
                        cmp::Ordering::Equal => continue,
                        cmp::Ordering::Greater => return self.rebuild_cache(),
                    }
                }
            };
            unread.push(path);
            starts.push(from);
        }
        if unread.is_empty() {
            return Ok(());
        }
        let read = read_segments(&unread, &starts)?;
        let mut marks = Vec::with_capacity(read.len());
        let mut pending = Vec::new();
        // The cache applies only the first record of a number in the order of the log, and
        // the sort keeps the order of the segments for one number: a later record of the
        // number changes nothing. So a record that 100,000 segments repeat is kept once.
        let mut numbers = HashSet::new();
        let mut unread_seq = 0;
        for (mark, records, unread) in read {
            marks.push(mark);
            unread_seq = unread.iter().map(|u| u.seq).fold(unread_seq, u64::max);
            for record in records {
                if record.seq <= applied {
                    return self.rebuild_cache();
                }
                if numbers.insert(record.seq) {
                    pending.push(record);
                }
            }
        }
        pending.sort_by_key(|r| r.seq);
        self.cache.apply(&pending, &marks)?;
        if !pending.is_empty() {
            self.new_version(None);
            self.labels_version = self.version;
        }
        // A record that this app cannot read holds its number: the next record takes a
        // number above it too.
        self.writer.continue_after(unread_seq)?;
        Ok(())
    }

    /// Replaces the cache with a replay of the whole log, in the order of `seq`. The next
    /// record takes a number above the highest number of the log. If the rebuild fails, the
    /// cache stays as it was, and the next change of the library rebuilds it first.
    pub fn rebuild_cache(&mut self) -> Result<(), StoreError> {
        self.rebuild().map(drop)
    }

    /// [`Store::rebuild_cache`] that gives the records of the log that this app cannot read.
    fn rebuild(&mut self) -> Result<Vec<UnreadRecord>, StoreError> {
        self.rebuild_due = true;
        #[cfg(test)]
        if std::mem::take(&mut self.fail_next_rebuild) {
            return Err(StoreError::Invalid(
                "injected failure of the cache rebuild".into(),
            ));
        }
        self.new_version(None);
        self.labels_version = self.version;
        let paths = self.segments()?;
        let read = read_segments(&paths, &[])?;
        let mut marks = Vec::with_capacity(read.len());
        let mut records = Vec::new();
        let mut numbers = HashSet::new();
        let mut unread = Vec::new();
        for (mark, segment, unread_records) in read {
            marks.push(mark);
            unread.extend(unread_records);
            records.extend(segment.into_iter().filter(|r| numbers.insert(r.seq)));
        }
        records.sort_by_key(|r| r.seq);
        self.cache.replace(&records, &marks)?;
        let applied = self.cache.applied()?;
        // A record that this app cannot read holds its number: the next record takes a
        // number above it too.
        let unread_seq = unread.iter().map(|u| u.seq).max().unwrap_or(0);
        self.writer.continue_after(applied.max(unread_seq))?;
        self.rebuild_due = false;
        Ok(unread)
    }

    /// The end of a compaction after the renames of its commit: rebuilds the cache, then
    /// deletes the blobs of the commit ([`Store::delete_purged_blobs`]). The cache then knows
    /// each blob that a book that stays names. Gives the count of the blobs that it deleted.
    fn rebuild_after_compaction(&mut self, commit: Commit) -> Result<u32, StoreError> {
        let deleted = self
            .rebuild()
            .and_then(|unread| self.delete_purged_blobs(&commit.blobs, &unread));
        match deleted {
            Ok(_) => self.finished_compaction = Some(commit.at),
            Err(_) => self.unfinished_compaction = Some(commit),
        }
        deleted
    }

    /// Deletes each blob of `blobs` (the blobs that only removed books used, as a
    /// compaction found them) that no record of a book that stays names, and that no record
    /// of `unread` names. Gives the count of the blobs that it deleted. The cache must hold
    /// the log after the compaction.
    ///
    /// The check runs at each delete, also at the open that finishes a compaction again:
    /// a book that the user added after the compaction can name a blob of the list again,
    /// because the name of a blob is the hash of its bytes. A record that this app cannot
    /// read can be of a book that stays, so a blob whose hash its line holds stays too.
    fn delete_purged_blobs(
        &self,
        blobs: &[BlobRef],
        unread: &[UnreadRecord],
    ) -> Result<u32, StoreError> {
        let mut deleted = 0;
        for blob in blobs {
            if self.cache.blob_of_a_book_that_stays(blob)?
                || unread.iter().any(|u| u.line.contains(&blob.hash))
            {
                continue;
            }
            if self.blobs.delete(blob)? {
                deleted += 1;
            }
        }
        Ok(deleted)
    }

    /// Deletes removed books for good. It rewrites only the segments that hold records
    /// of removed books, and it deletes the blobs that only removed books used. The
    /// user starts compaction; the store never runs it on its own.
    pub fn compact(&mut self) -> Result<CompactReport, StoreError> {
        Ok(self
            .compact_with(&mut |_| true)?
            .expect("a compaction that is never stopped finishes"))
    }

    /// [`Store::compact`] with progress. `progress` gets the percent done, from 0 to 100,
    /// and returns `false` to stop. A stop takes effect only before the commit point:
    /// until then, compaction writes only temporary files, and a stop deletes them, so
    /// the library stays as it was (`None`). After the commit point (the first segment
    /// replaced), compaction ignores the answer and finishes.
    pub fn compact_with(
        &mut self,
        progress: &mut dyn FnMut(u8) -> bool,
    ) -> Result<Option<CompactReport>, StoreError> {
        if !progress(0) {
            return Ok(None);
        }
        let mut report = CompactReport::default();
        if let Some(commit) = self.unfinished_compaction.take() {
            report.blobs_deleted = self.rebuild_after_compaction(commit)?;
        }
        self.catch_up_if_behind()?;
        let purge: HashSet<BookId> = self.cache.removed_books()?.into_iter().collect();
        if purge.is_empty() {
            progress(100);
            return Ok(Some(report));
        }
        // Compaction deletes no blob through a linked blob folder. It refuses here, before
        // it changes anything: after the commit point it must finish.
        self.blobs.check_not_linked()?;
        self.writer.rotate();
        // Reading the log is the first half of the work, writing the new segments the
        // second; the commit and the new cache follow.
        let paths = self.segments()?;
        let steps = paths.len().max(1) * 2;
        let percent = |step: usize| (step * 90 / steps) as u8;
        let mut segments = Vec::with_capacity(paths.len());
        for (index, path) in paths.iter().enumerate() {
            segments.push(log::read_segment(path)?);
            if !progress(percent(index + 1)) {
                return Ok(None);
            }
        }
        let mut kept_blobs = HashSet::new();
        let mut purged_blobs = HashSet::new();
        for record in segments.iter().flat_map(|s| &s.records) {
            let target = if record.event.book().is_some_and(|b| purge.contains(&b)) {
                &mut purged_blobs
            } else {
                &mut kept_blobs
            };
            target.extend(record.event.blobs().into_iter().cloned());
        }
        // The record with the highest sequence number keeps its number, so that the next
        // record of the log never reuses a number that a cache applied.
        // A record that this app cannot read holds its number too.
        let last_seq = segments
            .iter()
            .flat_map(|s| &s.records)
            .map(|r| r.seq)
            .chain(segments.iter().flat_map(|s| &s.unread).map(|u| u.seq))
            .max();
        // If a removed book has the highest book ID, its `book_removed` record stays,
        // without the book's data, so that the log keeps the ID as used.
        let max_kept = segments
            .iter()
            .flat_map(|s| &s.records)
            .filter_map(|r| r.event.book())
            .filter(|b| !purge.contains(b))
            .max();
        let keep_removed = purge.iter().copied().max().filter(|&b| Some(b) > max_kept);
        report.books_purged = u32::try_from(purge.len()).unwrap_or(u32::MAX);
        let mut merged_into_purged = HashSet::new();
        for record in segments.iter().flat_map(|s| &s.records) {
            if let Event::BooksMerged { kept, .. } = &record.event
                && purge.contains(&self.cache.end_of_merges(*kept)?)
            {
                merged_into_purged.insert(*kept);
            }
        }
        let purge = Purge {
            books: purge,
            keep_removed,
            merged_into_purged,
        };
        // Each rewritten segment goes to a temporary file first. A stop deletes them.
        let mut rewritten = Vec::new();
        for (index, segment) in segments.iter().enumerate() {
            if segment.records.iter().any(|r| purge.deletes(r)) {
                rewritten.push((write_rewritten(segment, &purge, last_seq)?, segment));
            }
            if !progress(percent(segments.len() + index + 1)) {
                return Ok(None);
            }
        }
        // The commit point: the list of the renames and of the blobs to delete reaches the disk
        // first. If the process stops after it, the next open finishes the compaction
        // ([`finish_compaction`]); before it, the next open removes the temporary files.
        // From the commit point on, each temporary segment stays on an error: the next open
        // renames it ([`finish_compaction`]). A commit file can reach the disk although its
        // write reports an error (a failed sync of the folder after the rename), so the
        // segments stay from before that write. A removed temporary segment would leave the
        // old segment, whose blobs the next open deletes. Before the commit point, the
        // sweep of the next open removes them: their process no longer runs.
        let rewritten: Vec<(PathBuf, &Segment)> = rewritten
            .into_iter()
            .map(|(temp, segment)| {
                let path = temp.path.clone();
                temp.keep();
                (path, segment)
            })
            .collect();
        let commit = Commit {
            at: self.clock.now(),
            renames: rewritten
                .iter()
                .map(|(temp, segment)| (file_name(temp), file_name(&segment.path)))
                .collect(),
            blobs: purged_blobs.difference(&kept_blobs).cloned().collect(),
        };
        let commit_file = self.log_root().join(COMMIT_FILE);
        let json = serde_json::to_vec(&commit).map_err(|e| StoreError::Invalid(e.to_string()))?;
        ryn_api::fs_temp::replace(&commit_file, &json)
            .map_err(|e| StoreError::io(&commit_file, e))?;
        for (temp, segment) in rewritten {
            fs::rename(&temp, &segment.path).map_err(|e| StoreError::io(&segment.path, e))?;
            sync_dir(
                segment
                    .path
                    .parent()
                    .expect("a segment is inside the log folder"),
            )?;
            report.segments_rewritten += 1;
        }
        progress(95);
        // The commit file stays until the caller recorded the time of the compaction
        // ([`Store::end_compaction`]). If the record fails, the next open finds the commit
        // file, has nothing left to do, and gives the time again. The caller records
        // the same time: the time of the commit ([`Store::take_finished_compaction`]).
        report.blobs_deleted += self.rebuild_after_compaction(commit)?;
        progress(100);
        Ok(Some(report))
    }

    /// Removes the commit file of a compaction whose time the caller recorded
    /// ([`Store::compact_with`], [`Store::take_finished_compaction`]). Without a commit
    /// file, nothing happens. A folder that does not sync keeps the removal all the same:
    /// if a power loss brings the commit file back, the next open finds nothing left to do
    /// but the time. A commit file that stays after a compaction that ended gives the next
    /// open no rename to do and no blob that a book names to delete, and the core records
    /// the time again.
    pub fn end_compaction(&mut self) -> Result<(), StoreError> {
        let file = self.log_root().join(COMMIT_FILE);
        match fs::remove_file(&file) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(StoreError::io(&file, e)),
        }
        let _ = sync_dir(&self.log_root());
        Ok(())
    }

    #[cfg(test)]
    fn fail_next_cache_apply(&mut self) {
        self.fail_next_apply = true;
    }

    #[cfg(test)]
    fn fail_next_cache_rebuild(&mut self) {
        self.fail_next_rebuild = true;
    }
}

/// The file of the commit of a compaction, in the folder of the log: `log/compaction.commit`.
/// Before its first rename, compaction writes it durably with `ryn_api::fs_temp::replace`.
/// The write of this file is the commit point.
const COMMIT_FILE: &str = "compaction.commit";

/// The commit of a compaction: the time of the compaction, the renames of its temporary
/// files over the segments, and the blobs that only removed books used.
#[derive(serde::Serialize, serde::Deserialize)]
pub(crate) struct Commit {
    at: Timestamp,
    renames: Vec<(String, String)>,
    blobs: Vec<BlobRef>,
}

/// Finishes a compaction whose process stopped after its commit point: each rename that is
/// left. The open then rebuilds the cache and deletes the blobs of the commit that no book
/// that stays names ([`Store::delete_purged_blobs`]). The commit file stays until the core
/// recorded the time ([`Store::end_compaction`]). Gives the commit, or `None` if there was
/// none to finish.
pub(crate) fn finish_compaction(log_root: &Path) -> Result<Option<Commit>, StoreError> {
    if !log::folder_exists(log_root)? {
        return Ok(None);
    }
    let file = log_root.join(COMMIT_FILE);
    let bytes = match fs::read(&file) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(StoreError::io(&file, e)),
    };
    let commit: Commit = serde_json::from_slice(&bytes).map_err(|e| {
        // Not UI text: an error of the storage, for developers.
        StoreError::Invalid(format!("{}: {e}", file.display()))
    })?;
    // Another device can write the commit file: every name is checked before the first rename.
    let renames = commit
        .renames
        .iter()
        .map(|(temp, segment)| paths_of_rename(log_root, temp, segment))
        .collect::<Option<Vec<_>>>()
        .ok_or_else(|| {
            StoreError::Invalid(format!(
                // Not UI text: an error of the storage, for developers.
                "{}: a rename is not of a rewritten segment",
                file.display()
            ))
        })?;
    for (temp, segment) in renames {
        if temp.exists() {
            fs::rename(&temp, &segment).map_err(|e| StoreError::io(&segment, e))?;
        }
    }
    sync_dir(log_root)?;
    // The commit file stays until the core recorded the time ([`Store::end_compaction`]).
    Ok(Some(commit))
}

/// The two files of a rename of a [`Commit`], or `None` if compaction cannot have written it.
fn paths_of_rename(log_root: &Path, temp: &str, segment: &str) -> Option<(PathBuf, PathBuf)> {
    // The rules of the system decide what one name is: on Unix, a sync tool can put `:` into
    // the name of a segment.
    let in_log = |name: &str| {
        let path = log_root.join(name);
        let is_one_name = path.parent() == Some(log_root) && file_name(&path) == name;
        is_one_name.then_some(path)
    };
    let temp = in_log(temp).filter(|path| {
        file_name(path).starts_with(".tmp-") && !crate::blob::is_not_regular(path)
    })?;
    let segment = in_log(segment).filter(|path| path.extension().is_some_and(|e| e == "jsonl"))?;
    Some((temp, segment))
}

/// The segments of the log, as [`log::list`] lists them. A segment must be a regular
/// file: the list skips a symbolic link, a named pipe, a device file, and every folder. A
/// link could lead the store into the log of another library, and compaction would
/// rewrite that log; a pipe or a device file would make the read wait for ever or never
/// end. The app never writes such an entry. The folder `log` itself must not be a link
/// either; that is an error for the library.
fn plain_segments(log_root: &Path) -> Result<Vec<PathBuf>, StoreError> {
    Ok(log::list(log_root)?.paths)
}

/// What the store keeps of one segment that it read: the mark of the cache (the name of
/// the segment and its length), its records from a start on, and its records that this app
/// cannot read ([`Segment::unread`]).
type ReadSegment = ((String, u64), Vec<LogRecord>, Vec<UnreadRecord>);

/// Reads the segments of `paths` in their order ([`log::read_each`]), each from its byte
/// offset in `starts` (from 0 if `starts` has none). Only the mark and the records stay of
/// each segment: a log of 100,000 segments does not keep 100,000 paths.
fn read_segments<P: AsRef<Path> + Sync>(
    paths: &[P],
    starts: &[u64],
) -> Result<Vec<ReadSegment>, StoreError> {
    log::read_each(paths, |index, segment| {
        let from = starts.get(index).copied().unwrap_or(0);
        let unread = segment.unread;
        let records = segment
            .records
            .into_iter()
            .zip(segment.offsets)
            .filter(|(_, offset)| *offset >= from)
            .map(|(record, _)| record)
            .collect();
        ((segment.name, segment.len), records, unread)
    })
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default()
        .to_owned()
}

/// What a compaction deletes from the log.
struct Purge {
    /// The removed books.
    books: HashSet<BookId>,
    /// The removed book whose `book_removed` record stays.
    keep_removed: Option<BookId>,
    /// The kept books of the merges whose chain ends at a removed book
    /// ([`Cache::end_of_merges`]). The record of any other merge stays, also if a later merge
    /// removed its kept book: it is a link of the way to the book that has the data.
    merged_into_purged: HashSet<BookId>,
}

impl Purge {
    /// True if compaction deletes `record`.
    fn deletes(&self, record: &LogRecord) -> bool {
        match &record.event {
            Event::BookRemoved { book } if Some(*book) == self.keep_removed => false,
            Event::BooksMerged { kept, .. } => self.merged_into_purged.contains(kept),
            event => event.book().is_some_and(|b| self.books.contains(&b)),
        }
    }
}

/// Writes `segment` without the records that `purge` deletes to a temporary file in its
/// folder. The record of `last_seq` stays as a `book_removed` record, without the data of its
/// book. Each other record keeps its bytes ([`log::rewrite`]): also the fields that a newer
/// build added, and each record that this app cannot read, in its place
/// (`docs/information/storage.md`, "Change the log or its records"). The caller renames the
/// file over the segment.
fn write_rewritten(
    segment: &Segment,
    purge: &Purge,
    last_seq: Option<u64>,
) -> Result<crate::blob::TempFile, StoreError> {
    use std::io::Write;
    let text = log::rewrite(segment, |record| {
        let Some(book) = record.event.book().filter(|_| purge.deletes(record)) else {
            return Rewrite::Keep;
        };
        if Some(record.seq) == last_seq {
            // This record carries no data of the book, only its sequence number.
            Rewrite::Replace(LogRecord {
                event: Event::BookRemoved { book },
                ..record.clone()
            })
        } else {
            Rewrite::Drop
        }
    })?;
    let dir = segment
        .path
        .parent()
        .expect("a segment is inside the log folder");
    let mut temp = tempfile_in(dir)?;
    temp.file
        .write_all(text.as_bytes())
        .and_then(|()| temp.file.sync_all())
        .map_err(|e| StoreError::io(&temp.path, e))?;
    Ok(temp)
}

#[cfg(test)]
#[path = "store_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "store_compaction_commit_tests.rs"]
mod compaction_commit_tests;

/// A compaction after a chain of merges keeps the way to the kept book.
#[cfg(test)]
#[path = "store_merge_chain_compaction_tests.rs"]
mod merge_chain_compaction_tests;

#[cfg(test)]
#[path = "store_open_sweep_tests.rs"]
mod open_sweep_tests;

#[cfg(test)]
#[path = "store_changes_tests.rs"]
mod changes_tests;

/// A cache that does not take a write: the append is all or nothing (`Store::append`).
#[cfg(test)]
#[path = "store_cache_refuses_write_tests.rs"]
mod cache_refuses_write_tests;

/// A rebuild of the cache that fails keeps the cache and the IDs of its books.
#[cfg(test)]
#[path = "store_failed_rebuild_tests.rs"]
mod failed_rebuild_tests;

/// A step that a test runs in the middle of [`Store::open`], after the open of the cache:
/// for example, the folder of the library goes away.
#[cfg(test)]
pub(crate) mod during_open {
    use std::cell::RefCell;

    type Step = Box<dyn FnOnce()>;

    thread_local! {
        static STEP: RefCell<Option<Step>> = const { RefCell::new(None) };
    }

    /// The next open on this thread runs `step` once.
    pub(crate) fn set(step: impl FnOnce() + 'static) {
        STEP.with(|cell| *cell.borrow_mut() = Some(Box::new(step)));
    }

    pub(super) fn run() {
        if let Some(step) = STEP.with(|cell| cell.borrow_mut().take()) {
            step();
        }
    }
}

/// The folder of a library goes away while the library opens: the open fails.
#[cfg(test)]
#[path = "store_folder_gone_while_open_tests.rs"]
mod folder_gone_while_open_tests;

/// The folder of an open library goes away or is replaced, before or after a change.
#[cfg(test)]
#[path = "store_folder_replaced_while_open_tests.rs"]
mod folder_replaced_while_open_tests;

#[cfg(test)]
#[path = "store_many_segments_tests.rs"]
mod many_segments_tests;

/// A record that the reader of the log would leave out: the append refuses it.
#[cfg(test)]
#[path = "store_records_over_the_limit_tests.rs"]
mod records_over_the_limit_tests;
