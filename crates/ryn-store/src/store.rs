use std::cmp;
use std::collections::HashSet;
use std::fs;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use ryn_api::{BookId, CompactReport, Timestamp};

use crate::StoreError;
use crate::blob::{BlobRef, BlobStore, sync_dir, tempfile_in};
use crate::cache::{Cache, MAX_BOOK_ID, damage_reports};
use crate::event::Event;
use crate::log::{self, LogRecord, Rewrite, Segment, SegmentWriter, UnreadRecord};

pub trait Clock: Send + Sync {
    fn now(&self) -> Timestamp;
}

pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> Timestamp {
        Timestamp::now()
    }
}

/// The write order of a change: the blob, the write lock of SQLite, the record (flushed to disk),
/// the cache.
pub struct Store {
    data_dir: PathBuf,
    blobs: BlobStore,
    cache: Cache,
    writer: SegmentWriter,
    clock: Arc<dyn Clock>,
    before_append: Option<BeforeAppend>,
    version: u64,
    labels_version: u64,
    highlight_removed_version: u64,
    changes: Changes,
    cache_behind: bool,
    rebuild_due: bool,
    cache_state: CacheState,
    checked_damage_reports: u64,
    /// The next compaction ends it first: its own commit file takes the place of the one that
    /// lists the blobs.
    unfinished_compaction: bool,
    finished_compaction: Option<Timestamp>,
    reserved_book_id: u64,
    #[cfg(test)]
    fail_next_apply: bool,
    #[cfg(test)]
    fail_next_rebuild: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CacheState {
    Whole,
    /// Its files stay until the log is read: a log that does not read makes no other cache.
    Damaged,
    /// Its files went, and the records are not in the new ones yet: a read would show a library
    /// without books.
    Emptied,
}

pub type BeforeAppend = fn(&Path) -> Result<(), StoreError>;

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

fn removes_highlight(event: &Event) -> bool {
    matches!(event, Event::AnnotationRemoved { .. })
}

#[derive(Default)]
struct Changes(std::collections::VecDeque<Change>);

/// `books` is `None` if the change can touch any book.
struct Change {
    from: u64,
    to: u64,
    books: Option<Vec<BookId>>,
}

const KEPT_CHANGES: usize = 64;

impl Changes {
    /// A reading writes a change of its book at each stop on a page. Without the merge, a few
    /// minutes fill [`KEPT_CHANGES`], and the list reads every row again.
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

fn next_version() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

impl Store {
    pub fn open(
        data_dir: &Path,
        cache_path: &Path,
        clock: Arc<dyn Clock>,
        person: &str,
    ) -> Result<Store, StoreError> {
        crate::log::make_folder(data_dir)?;
        let log_root = data_dir.join("log");
        // Before the sweep: it would remove the new segments of a compaction that stopped after its
        // commit point.
        let finished = finish_compaction(&log_root)?;
        sweep_if_whole(data_dir, &log_root);
        let (cache, fresh) = Cache::open(cache_path)?;
        #[cfg(test)]
        during_open::run();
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
            highlight_removed_version: version,
            changes: Changes::default(),
            cache_behind: false,
            rebuild_due: false,
            cache_state: CacheState::Whole,
            checked_damage_reports: 0,
            unfinished_compaction: false,
            finished_compaction: None,
            reserved_book_id: 0,
            #[cfg(test)]
            fail_next_apply: false,
            #[cfg(test)]
            fail_next_rebuild: false,
        };
        if let Err(error) = store.catch_up_listed(&listing.paths) {
            if !error.is_damaged_cache() {
                return Err(error);
            }
            store.cache_state = CacheState::Damaged;
            store.rebuild_cache()?;
        }
        drop(listing);
        if let Some(commit) = finished {
            let unread = store.rebuild()?;
            match store.delete_after_compaction(commit, &unread) {
                // The commit file stays, so the next compaction or open deletes the held file.
                Err(StoreError::Io { source, .. }) if ryn_api::fs_retry::is_busy(&source) => {}
                Err(error) => return Err(error),
                Ok(_) => {}
            }
        }
        // If the cache applied a higher number, the log was restored under a newer cache, or an
        // older segment holds a higher number. A rebuild takes the highest number of the log, so
        // the cache never skips a change.
        // A fresh cache read the whole log already.
        let applied = store.cache.applied()?;
        if fresh {
            store.writer.continue_after(applied)?;
        } else if applied > store.writer.last_seq() {
            store.rebuild_cache()?;
        }
        store.mend_cache()?;
        // A log folder that is gone reads as an empty log: if the folder went away during the open,
        // the library would open without books.
        if !data_dir.is_dir() {
            return Err(StoreError::io(
                &log_root,
                std::io::Error::from(std::io::ErrorKind::NotFound),
            ));
        }
        Ok(store)
    }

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

    pub fn take_finished_compaction(&mut self) -> Option<Timestamp> {
        self.finished_compaction.take()
    }

    pub fn now(&self) -> Timestamp {
        self.clock.now()
    }

    pub fn version(&self) -> u64 {
        self.version
    }

    pub fn labels_version(&self) -> u64 {
        self.labels_version
    }

    /// The version at the last delete of a highlight. While it stays, the last version of each deleted
    /// highlight stays too.
    pub fn highlight_removed_version(&self) -> u64 {
        self.highlight_removed_version
    }

    /// `None` if the store does not know: the change is too old, or it can change any book.
    pub fn books_changed_since(&self, version: u64) -> Option<HashSet<BookId>> {
        self.changes.since(version, self.version)
    }

    fn new_version(&mut self, books: Option<Vec<BookId>>) {
        let from = self.version;
        self.version = next_version();
        self.changes.push(from, self.version, books);
    }

    pub fn current_segment(&self) -> &Path {
        self.writer.segment_path()
    }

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

    /// The catch-up comes first: else a new book could take the ID of a book that only the log
    /// holds, and replace it.
    pub fn highest_book_id(&mut self) -> Result<u64, StoreError> {
        self.catch_up_if_behind()?;
        self.cache.max_book_id()
    }

    /// A calibre import keeps the book IDs of calibre and adds one book at a time, while "Add
    /// books" can run.
    pub fn reserve_book_ids(&mut self, book: BookId) {
        self.reserved_book_id = self.reserved_book_id.max(book.0);
    }

    pub fn put_blob_file(&self, source: &Path, extension: &str) -> Result<BlobRef, StoreError> {
        self.blobs.put_file(source, extension)
    }

    pub fn put_blob_bytes(&self, bytes: &[u8], extension: &str) -> Result<BlobRef, StoreError> {
        self.blobs.put_bytes(bytes, extension)
    }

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
        self.catch_up_if_behind()?;
        let ts = self.clock.now();
        let write = self.cache.begin_write()?;
        let records = match self.writer.append(ts, &events) {
            Ok(records) => records,
            Err(error) => {
                drop(write);
                if self.writer.take_unsure() {
                    self.cache_behind = self.catch_up().is_err();
                }
                return Err(error);
            }
        };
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
            if events.iter().any(removes_highlight) {
                self.highlight_removed_version = self.version;
            }
            return Ok(records);
        };
        // A commit can fail after it reached the file, so the next append compares the cache with
        // the log first.
        self.cache_behind = true;
        if let Err(undo_error) = self.writer.undo_last_append() {
            self.writer.take_unsure();
            self.cache_behind = self.catch_up().is_err();
            return Err(undo_error);
        }
        Err(error)
    }

    fn catch_up_if_behind(&mut self) -> Result<(), StoreError> {
        if !self.writer.reopen()? {
            let listing = log::list(&self.log_root())?;
            let same = self.writer.begins_after(&listing)
                && self.cache_knows(&listing.paths)?
                && self.data_dir.is_dir();
            if !same {
                // If the log is gone, the step fails here and the store stays as it is.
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

    /// A segment that only grew counts as another one: a backup from before a compaction holds a
    /// longer segment with the same name.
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

    /// A record with an applied number or a shorter segment shows a log that changed under the
    /// cache (a restore, another program): the store rebuilds the cache.
    fn catch_up(&mut self) -> Result<(), StoreError> {
        let paths = self.segments()?;
        self.catch_up_listed(&paths)
    }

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

    fn catch_up_listed(&mut self, paths: &[PathBuf]) -> Result<(), StoreError> {
        let applied = self.cache.applied()?;
        let marked = self.cache.applied_segments()?;
        let mut unread: Vec<&Path> = Vec::new();
        let mut starts: Vec<u64> = Vec::new();
        for path in paths {
            let name = file_name(path);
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
            self.highlight_removed_version = self.version;
        }
        // A record that this app cannot read holds its number: the next record takes a number above
        // it too.
        self.writer.continue_after(unread_seq)?;
        Ok(())
    }

    pub fn rebuild_cache(&mut self) -> Result<(), StoreError> {
        self.rebuild().map(drop)
    }

    /// Call it before each use of the store: SQLite finds a damaged page only when a call reads it,
    /// and that call fails.
    pub fn mend_cache(&mut self) -> Result<(), StoreError> {
        let reports = damage_reports();
        let reported = std::mem::replace(&mut self.checked_damage_reports, reports) != reports;
        if reported && self.cache.is_damaged() {
            self.cache_state = CacheState::Damaged;
        }
        if self.cache_state == CacheState::Emptied
            || (reported && self.cache_state == CacheState::Damaged)
        {
            let rebuilt = self.rebuild_cache();
            if self.cache_state == CacheState::Emptied {
                return rebuilt;
            }
        }
        Ok(())
    }

    fn replace_cache(
        &mut self,
        records: &[LogRecord],
        marks: &[(String, u64)],
    ) -> Result<(), StoreError> {
        if self.cache_state == CacheState::Whole {
            match self.cache.replace(records, marks) {
                Err(error) if error.is_damaged_cache() => {}
                replaced => return replaced,
            }
        }
        self.cache_state = CacheState::Emptied;
        self.cache.make_again()?;
        self.cache.replace(records, marks)?;
        self.cache_state = CacheState::Whole;
        Ok(())
    }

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
        self.highlight_removed_version = self.version;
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
        self.replace_cache(&records, &marks)?;
        let applied = self.cache.applied()?;
        let unread_seq = unread.iter().map(|u| u.seq).max().unwrap_or(0);
        self.writer.continue_after(applied.max(unread_seq))?;
        self.rebuild_due = false;
        Ok(unread)
    }

    fn rebuild_after_compaction(&mut self, commit: Commit) -> Result<u32, StoreError> {
        let unread = self.rebuild()?;
        self.delete_after_compaction(commit, &unread)
    }

    fn delete_after_compaction(
        &mut self,
        commit: Commit,
        unread: &[UnreadRecord],
    ) -> Result<u32, StoreError> {
        let deleted = self.delete_purged_blobs(&commit.blobs, unread);
        self.unfinished_compaction = deleted.is_err();
        if deleted.is_ok() {
            self.finished_compaction = Some(commit.at);
        }
        deleted
    }

    /// A book added after the compaction can name a blob of the list again, because the name of a
    /// blob is the hash of its bytes.
    /// A record that this app cannot read can be of a book that stays.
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

    pub fn compact(&mut self) -> Result<CompactReport, StoreError> {
        Ok(self
            .compact_with(&mut |_| true)?
            .expect("a compaction that is never stopped finishes"))
    }

    /// `progress` gets the percent done and returns `false` to stop. A stop gives `None`, and it
    /// works only before the commit point: the write of `COMMIT_FILE`.
    pub fn compact_with(
        &mut self,
        progress: &mut dyn FnMut(u8) -> bool,
    ) -> Result<Option<CompactReport>, StoreError> {
        if !progress(0) {
            return Ok(None);
        }
        let mut report = CompactReport::default();
        if self.unfinished_compaction
            && let Some(commit) = finish_compaction(&self.log_root())?
        {
            report.blobs_deleted = self.rebuild_after_compaction(commit)?;
        }
        self.catch_up_if_behind()?;
        let purge: HashSet<BookId> = self.cache.removed_books()?.into_iter().collect();
        if purge.is_empty() {
            progress(100);
            return Ok(Some(report));
        }
        // Here, before any change: after the commit point, compaction must finish.
        self.blobs.check_not_linked()?;
        self.writer.rotate();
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
        // The next record must never reuse a number that a cache applied. A record that this app
        // cannot read holds its number too.
        let last_seq = segments
            .iter()
            .flat_map(|s| &s.records)
            .map(|r| r.seq)
            .chain(segments.iter().flat_map(|s| &s.unread).map(|u| u.seq))
            .max();
        // The log must keep the highest book ID as used, so its `book_removed` record stays.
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
        let mut rewritten = Vec::new();
        for (index, segment) in segments.iter().enumerate() {
            if segment.records.iter().any(|r| purge.deletes(r)) {
                rewritten.push((write_rewritten(segment, &purge, last_seq)?, segment));
            }
            if !progress(percent(segments.len() + index + 1)) {
                return Ok(None);
            }
        }
        // The temporary segments stay from before the write of the commit file: that file can reach
        // the disk although its write reports an error, and the next open then renames them.
        // A removed temporary segment would leave the old segment, whose blobs the next open
        // deletes.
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
        self.unfinished_compaction = true;
        ryn_api::fs_temp::replace(&commit_file, &json)
            .map_err(|e| StoreError::io(&commit_file, e))?;
        for (temp, segment) in rewritten {
            ryn_api::fs_retry::rename(&temp, &segment.path)
                .map_err(|e| StoreError::io(&segment.path, e))?;
            sync_dir(
                segment
                    .path
                    .parent()
                    .expect("a segment is inside the log folder"),
            )?;
            report.segments_rewritten += 1;
        }
        progress(95);
        // The commit file stays until the caller recorded the time ([`Store::end_compaction`]): if
        // the record fails, the next open gives the time again.
        report.blobs_deleted += self.rebuild_after_compaction(commit)?;
        progress(100);
        Ok(Some(report))
    }

    pub fn end_compaction(&mut self) -> Result<(), StoreError> {
        let file = self.log_root().join(COMMIT_FILE);
        match ryn_api::fs_retry::remove_file(&file) {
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

/// Before the open of the cache: on a full disk, it can need the space of these files. The log is
/// read only if there is such a file, and a damaged library keeps each of its files.
fn sweep_if_whole(data_dir: &Path, log_root: &Path) {
    let folders = [data_dir, log_root];
    let left = |folder: &&Path| !ryn_api::fs_temp::stopped_files(folder).is_empty();
    let reads = || plain_segments(log_root).and_then(|paths| log::check_reads(&paths));
    if folders.iter().any(left) && reads().is_ok() {
        for folder in folders {
            ryn_api::fs_temp::sweep(folder);
        }
    }
}

/// The write of this file is the commit point: it comes before the first rename.
const COMMIT_FILE: &str = "compaction.commit";

/// A larger commit file fails the open. The names of more than three million files of removed
/// books fit.
const MAX_COMMIT_BYTES: u64 = 256 * 1024 * 1024;

#[derive(serde::Serialize, serde::Deserialize)]
pub(crate) struct Commit {
    at: Timestamp,
    renames: Vec<(String, String)>,
    blobs: Vec<BlobRef>,
}

pub(crate) fn finish_compaction(log_root: &Path) -> Result<Option<Commit>, StoreError> {
    if !log::folder_exists(log_root)? {
        return Ok(None);
    }
    let file = log_root.join(COMMIT_FILE);
    let (opened, len) = match log::open_log_file(&file) {
        Ok(opened) => opened,
        Err(StoreError::Io { source, .. }) if source.kind() == std::io::ErrorKind::NotFound => {
            return Ok(None);
        }
        Err(_) if file.is_dir() => {
            return Err(StoreError::Invalid(format!(
                // Not UI text: an error of the storage, for developers.
                "{}: the file is a folder",
                file.display()
            )));
        }
        Err(e) => return Err(e),
    };
    if len > MAX_COMMIT_BYTES {
        return Err(StoreError::Invalid(format!(
            // Not UI text: an error of the storage, for developers.
            "{}: the file has {len} bytes; it has at most {MAX_COMMIT_BYTES}",
            file.display()
        )));
    }
    let mut bytes = Vec::new();
    opened
        .take(len)
        .read_to_end(&mut bytes)
        .map_err(|e| StoreError::io(&file, e))?;
    let commit: Commit = serde_json::from_slice(&bytes).map_err(|e| {
        // Not UI text: an error of the storage, for developers.
        StoreError::Invalid(format!("{}: {e}", file.display()))
    })?;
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
    // A new segment that is a link stays in the list: `check_reads` refuses it.
    let renames: Vec<_> = renames
        .into_iter()
        .filter(|(temp, _)| temp.exists() || temp.is_symlink())
        .collect();
    // The log as it is after the renames: a damaged library keeps each of its files.
    let mut after = plain_segments(log_root)?;
    after.retain(|path| renames.iter().all(|(_, segment)| segment != path));
    after.extend(renames.iter().map(|(temp, _)| temp.clone()));
    log::check_reads(&after)?;
    for (temp, segment) in renames {
        if temp.exists() {
            ryn_api::fs_retry::rename(&temp, &segment).map_err(|e| StoreError::io(&segment, e))?;
        }
    }
    sync_dir(log_root)?;
    Ok(Some(commit))
}

fn paths_of_rename(log_root: &Path, temp: &str, segment: &str) -> Option<(PathBuf, PathBuf)> {
    let in_log = |name: &str| {
        let path = log_root.join(name);
        let is_one_name = path.parent() == Some(log_root) && file_name(&path) == name;
        is_one_name.then_some(path)
    };
    let temp = in_log(temp).filter(|path| {
        // The segment behind a link can be whole, so a link is no damage.
        file_name(path).starts_with(".tmp-")
            && (path.is_symlink() || !crate::blob::is_not_regular(path))
    })?;
    let segment = in_log(segment).filter(|path| path.extension().is_some_and(|e| e == "jsonl"))?;
    Some((temp, segment))
}

/// The `AnnotationSet` records of a highlight, the oldest first. They stay in the log after a delete
/// of the highlight, until a compaction purges its book.
/// A damaged record is left out: a library with one opens and takes changes.
pub fn highlight_versions(data_dir: &Path, id: &str) -> Result<Vec<Event>, StoreError> {
    #[cfg(any(test, feature = "test-support"))]
    crate::test_step::run();
    let is_version = |record: &LogRecord| match &record.event {
        Event::AnnotationSet { id: of, .. } => of == id,
        _ => false,
    };
    let paths = plain_segments(&data_dir.join("log"))?;
    let read = log::read_each_that_reads(&paths, |segment| {
        let numbers: Vec<u64> = segment.records.iter().map(|r| r.seq).collect();
        let versions: Vec<LogRecord> = segment.records.into_iter().filter(is_version).collect();
        (numbers, versions)
    })?;
    let mut seen = HashSet::new();
    let mut found = Vec::new();
    for (numbers, versions) in read {
        // Of two records with one number, the cache has the first.
        found.extend(versions.into_iter().filter(|r| !seen.contains(&r.seq)));
        seen.extend(numbers);
    }
    found.sort_by_key(|record| record.seq);
    Ok(found.into_iter().map(|record| record.event).collect())
}

fn plain_segments(log_root: &Path) -> Result<Vec<PathBuf>, StoreError> {
    Ok(log::list(log_root)?.paths)
}

type ReadSegment = ((String, u64), Vec<LogRecord>, Vec<UnreadRecord>);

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

struct Purge {
    books: HashSet<BookId>,
    keep_removed: Option<BookId>,
    /// The kept books of the merges whose chain ends at a removed book. Any other merge stays: it
    /// is a link of the way to the book that has the data.
    merged_into_purged: HashSet<BookId>,
}

impl Purge {
    fn deletes(&self, record: &LogRecord) -> bool {
        match &record.event {
            Event::BookRemoved { book } if Some(*book) == self.keep_removed => false,
            Event::BooksMerged { kept, .. } => self.merged_into_purged.contains(kept),
            event => event.book().is_some_and(|b| self.books.contains(&b)),
        }
    }
}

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

#[cfg(test)]
#[path = "store_merge_chain_compaction_tests.rs"]
mod merge_chain_compaction_tests;

#[cfg(test)]
#[path = "store_highlight_versions_tests.rs"]
mod highlight_versions_tests;

#[cfg(test)]
#[path = "store_open_sweep_tests.rs"]
mod open_sweep_tests;

#[cfg(test)]
#[path = "store_changes_tests.rs"]
mod changes_tests;

#[cfg(test)]
#[path = "store_cache_refuses_write_tests.rs"]
mod cache_refuses_write_tests;

#[cfg(test)]
#[path = "store_failed_rebuild_tests.rs"]
mod failed_rebuild_tests;

#[cfg(test)]
#[path = "store_damaged_cache_tests.rs"]
mod damaged_cache_tests;

#[cfg(test)]
#[path = "store_damaged_log_tests.rs"]
mod damaged_log_tests;

#[cfg(test)]
pub(crate) mod during_open {
    use std::cell::RefCell;

    type Step = Box<dyn FnOnce()>;

    thread_local! {
        static STEP: RefCell<Option<Step>> = const { RefCell::new(None) };
    }

    pub(crate) fn set(step: impl FnOnce() + 'static) {
        STEP.with(|cell| *cell.borrow_mut() = Some(Box::new(step)));
    }

    pub(super) fn run() {
        if let Some(step) = STEP.with(|cell| cell.borrow_mut().take()) {
            step();
        }
    }
}

#[cfg(test)]
#[path = "store_folder_gone_while_open_tests.rs"]
mod folder_gone_while_open_tests;

#[cfg(test)]
#[path = "store_folder_replaced_while_open_tests.rs"]
mod folder_replaced_while_open_tests;

#[cfg(test)]
#[path = "store_many_segments_tests.rs"]
mod many_segments_tests;

#[cfg(test)]
#[path = "store_records_over_the_limit_tests.rs"]
mod records_over_the_limit_tests;
