//! High-resolution covers: which fetched cover a book gets, and "Find better covers" on a selection
//! of books.
//!
//! A fetch never replaces a cover that the user chose. It replaces another cover only with a taller
//! one. The record `cover_set` keeps the origin of each cover.
//!
//! "Find better covers" is a job. It asks the sources about one book at a time, at most 1 request
//! per second to Open Library, and keeps each taller cover in the cache folder `found-covers`.
//! Nothing changes in the library until the user applies the review.
//!
//! A search for a taller cover that every source answers, and that finds none for a small cover,
//! settles the Small cover finding of that cover: the record `taller_cover_not_found` with the
//! book, the cover blob, and the IDs of the sources that it asked (`settled`). A source that does
//! not know the book answered. "Fetch a cover" of the finding and "Find better covers" write it,
//! and ask the same sources.

use ryn_text::text;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use parking_lot::Mutex;
use ryn_api::{
    ApiError, ApiResult, BookDetail, BookId, CoverChange, CoverImage, CoverKept, CoverOrigin,
    CoverSize, FoundCovers, Job, JobId, JobKind, JobState, KeptCover, LibraryId,
};
use ryn_store::{Event, Store};

use crate::config::io_error;
use crate::found_details::query_of;
use crate::jobs::{Slot, Work};
use crate::{DetailsHost, StoreLock, append, lock_store, store_error};

/// The time between two requests to Open Library during "Find better covers". The Covers
/// API asks apps not to download in bulk.
pub(crate) const PACE: Duration = Duration::from_secs(1);

/// The size of the cover at `path`, from its header alone (`ryn_formats::raster`): the header
/// reader of the `image` crate inflates the colour profile of a PNG. A file that is no image
/// has no size, and a file that is gone from a folder that is there counts as no cover. Any
/// other error of the read is a fault of the computer, and its error is the answer: a disk
/// error never counts as a book without a cover.
pub(crate) fn image_size(path: &Path) -> ApiResult<Option<CoverSize>> {
    match ryn_formats::raster::file_size(path) {
        Ok(size) => Ok(size.map(|(width, height)| CoverSize { width, height })),
        Err(error)
            if error.kind() == std::io::ErrorKind::NotFound
                && path.parent().is_some_and(Path::is_dir) =>
        {
            Ok(None)
        }
        Err(error) => Err(io_error(path, error)),
    }
}

#[derive(Debug, Clone, Default)]
pub struct Current {
    pub(crate) path: Option<PathBuf>,
    pub size: Option<CoverSize>,
    pub(crate) origin: Option<CoverOrigin>,
}

impl Current {
    pub fn of(store: &Store, cover: Option<&Path>, book: BookId) -> ApiResult<Current> {
        let origin = store.cache().cover_origin(book).map_err(store_error)?;
        Ok(Current {
            path: cover.map(Path::to_owned),
            size: match cover {
                Some(path) => image_size(path)?,
                None => None,
            },
            origin,
        })
    }

    /// True if the user chose the cover: no fetch replaces it.
    fn is_chosen(&self) -> bool {
        self.origin.as_ref().is_some_and(CoverOrigin::is_chosen)
    }

    /// True if a fetch may give the book a cover of `height` pixels: the book has no
    /// cover, or the cover is not the user's choice and the fetched cover is taller. A
    /// cover that is no image or that is gone counts as no cover; a read error stops the
    /// step before (`image_size`). A record without an origin counts as
    /// not chosen.
    pub fn takes(&self, height: u32) -> bool {
        if self.path.is_none() {
            return true;
        }
        if self.is_chosen() {
            return false;
        }
        self.size.is_none_or(|size| height > size.height)
    }
}

/// The record that the search of `sources` found no taller cover for the current cover of `book`,
/// if the cover is small: a cover of known size, less than `SMALL_COVER` (870) pixels high. A book
/// without a cover, or with a cover that does not read or is not small, gets none: no finding needs
/// it. A search without a source asked nothing and settles nothing.
fn settled(book: BookId, current: &Current, sources: Vec<String>) -> Option<Event> {
    if sources.is_empty() || current.size?.height >= ryn_api::health::SMALL_COVER {
        return None;
    }
    let cover = current
        .path
        .as_deref()?
        .file_name()?
        .to_str()?
        .parse()
        .ok()?;
    Some(Event::TallerCoverNotFound {
        book,
        cover,
        sources,
    })
}

/// Appends each record of `events` whose book still has the cover that the record names. A book
/// whose cover changed while the sources answered, or that was removed since the search, gets none.
fn append_settled(store: &mut Store, events: Vec<Event>) -> ApiResult<()> {
    let mut still = Vec::new();
    for event in events {
        let Event::TallerCoverNotFound { book, cover, .. } = &event else {
            continue;
        };
        let now = store
            .cache()
            .book(*book, store.blobs())
            .map_err(store_error)?
            .and_then(|d| d.row.cover_path);
        if now.as_deref().and_then(Path::file_name) == Some(cover.file_name().as_ref()) {
            still.push(event);
        }
    }
    if !still.is_empty() {
        append(store, still)?;
    }
    Ok(())
}

struct Run {
    library: LibraryId,
    found: FoundCovers,
    /// For each found cover: its file in the cache, and the cover file of the book at the
    /// time of the run. A book whose cover changed since keeps it.
    files: HashMap<BookId, (PathBuf, Option<PathBuf>)>,
}

/// The runs of "Find better covers" since the core started, by job.
#[derive(Default)]
pub(crate) struct Runs {
    runs: Mutex<HashMap<JobId, Arc<Mutex<Run>>>>,
    /// The time between two requests to Open Library. Tests set it shorter.
    pace: Mutex<Option<Duration>>,
}

/// The folder of the found covers: `<cache>/found-covers`. Its files are named by their
/// content hash, so a client of another Mac can keep a copy by path.
pub fn found_folder(cache_root: &Path) -> PathBuf {
    cache_root.join("found-covers")
}

/// Keeps the found cover `bytes` in the folder of the found covers, and gives its file.
/// The cache root stays: if it went away, the step fails with the message of the missing
/// folder. The file goes through a temporary file of this process (`fs_temp::replace`):
/// on an error it goes, and a file that a stopped process left goes with the sweep of the
/// folder, here and at the start of the core. A fault of the computer gives its message.
pub(crate) fn keep_found(cache_root: &Path, bytes: &[u8], extension: &str) -> ApiResult<PathBuf> {
    let folder = found_folder(cache_root);
    crate::config::make_folders(&folder, 1)?;
    ryn_api::fs_temp::sweep(&folder);
    let path = folder.join(format!("{}.{extension}", ryn_hash::sha256_hex(bytes)));
    if !ryn_api::fs_temp::holds(&path, bytes) {
        ryn_api::fs_temp::replace(&path, bytes).map_err(|e| io_error(&path, e))?;
    }
    Ok(path)
}

/// The bytes of the found cover `file` ([`keep_found`]). A file that is gone (a clean-up of the
/// cache) gives `None`: the review leaves out that cover and saves the rest. Any other error of
/// the read is a fault of the computer, and its error is the answer.
pub(crate) fn read_found(file: &Path) -> ApiResult<Option<Vec<u8>>> {
    match std::fs::read(file) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(io_error(file, e)),
    }
}

/// What a run needs of the core, without a borrow of it.
struct Context {
    store: Arc<StoreLock>,
    sources: Vec<Arc<dyn ryn_metadata::MetadataSource>>,
    http: Arc<dyn ryn_http::HttpClient>,
    names: HashMap<String, String>,
    cache_root: PathBuf,
    thumbs: PathBuf,
    /// The detail of a book (`DetailsHost::detail_reader`).
    detail: fn(&Store, BookId) -> ApiResult<BookDetail>,
}

impl Context {
    fn name(&self, id: &str) -> String {
        self.names.get(id).cloned().unwrap_or_else(|| id.to_owned())
    }

    fn source_ids(&self) -> Vec<String> {
        self.sources.iter().map(|s| s.id().to_owned()).collect()
    }

    /// Looks at one book: a change with the cover file of the book at this time, or the
    /// title and the reason that its cover stays. If every source answered and none has a
    /// taller cover, the record that settles the Small cover finding goes into `settle`.
    /// A fault of the network gives [`Stay::Fault`].
    fn look(
        &self,
        book: BookId,
        settle: &mut Vec<Event>,
    ) -> Result<(CoverChange, Option<PathBuf>), Stay<CoverKept>> {
        let (detail, current) = {
            let store =
                lock_store(&self.store).map_err(|e| (format!("{book}"), failed(&e.message)))?;
            let detail =
                (self.detail)(&store, book).map_err(|e| (format!("{book}"), failed(&e.message)))?;
            let current = Current::of(&store, detail.row.cover_path.as_deref(), book)
                .map_err(|e| (detail.row.title.clone(), failed(&e.message)))?;
            (detail, current)
        };
        let title = detail.row.title.clone();
        if current.is_chosen() {
            return Err(Stay::Kept(title, CoverKept::Chosen));
        }
        let query = query_of(&detail, None);
        let (merged, errors) = ryn_metadata::fetch_each(&self.sources, self.http.as_ref(), &query)
            .map_err(|e| Stay::of_fetch(&e, &title, CoverKept::Failed))?;
        // A whole answer without a taller cover settles the finding. A source that failed
        // could have had one.
        let mut none_taller = || {
            if errors.is_empty() {
                settle.extend(settled(book, &current, self.source_ids()));
            }
        };
        if merged.sources_used.is_empty() {
            none_taller();
            let reason = match errors.is_empty() {
                true => CoverKept::NotFound,
                false => failed(&crate::fetch_errors::failures(&errors)),
            };
            return Err(Stay::Kept(title, reason));
        }
        let Some(cover) = merged.cover.filter(|c| current.takes(c.height)) else {
            none_taller();
            return Err(Stay::Kept(title, CoverKept::NoTaller));
        };
        let source = merged
            .field_sources
            .get("cover")
            .cloned()
            .unwrap_or_default();
        let found = keep_found(&self.cache_root, &cover.bytes, &cover.extension)
            .map_err(|e| (title.clone(), failed(&e.message)))?;
        let thumb = current.path.as_deref().and_then(|path| {
            crate::covers::checked_thumbnail(&self.thumbs, path, crate::covers::GRID)
        });
        let change = CoverChange {
            book,
            title,
            authors: detail.row.authors.clone(),
            current: thumb,
            current_size: current.size,
            found,
            found_size: CoverSize {
                width: cover.width,
                height: cover.height,
            },
            source_name: self.name(&source),
            source,
        };
        Ok((change, current.path))
    }
}

fn failed(message: &str) -> CoverKept {
    CoverKept::Failed(message.to_owned())
}

/// Why a look of a paced job ("Find better covers", "Fetch missing details") at one book
/// gives no change.
pub(crate) enum Stay<R> {
    /// The book stays as it is: its title and the reason `R`.
    Kept(String, R),
    /// A fault of the network stopped the fetch. The run ends with the message of the
    /// fault: the next books would fail the same way.
    Fault(ryn_api::fault::Fault),
}

impl<R> From<(String, R)> for Stay<R> {
    fn from((title, reason): (String, R)) -> Stay<R> {
        Stay::Kept(title, reason)
    }
}

impl<R> Stay<R> {
    /// The end of a look at the book `title` whose fetch failed with `error`: the fault of
    /// the network, else the reason that `failed` makes of the words of the error.
    pub(crate) fn of_fetch(
        error: &ryn_metadata::MetadataError,
        title: &str,
        failed: impl FnOnce(String) -> R,
    ) -> Stay<R> {
        match error.net_fault() {
            Some(fault) => Stay::Fault(ryn_host::network::net_fault(fault)),
            None => Stay::Kept(title.to_owned(), failed(error.to_string())),
        }
    }
}

/// Runs "Find better covers" on `books`, one at a time. It stops after the current book
/// if the job is stopped. When it ends, it settles the Small cover finding of each book
/// that no source had a taller cover for; that changes no cover, so it needs no review.
fn run(slot: &Slot, context: &Context, books: &[BookId], start: usize, run: &Mutex<Run>) {
    let mut settle = Vec::new();
    let (state, message) = look_at_each(slot, context, books, start, run, &mut settle);
    let (state, message) = match lock_store(&context.store) {
        Ok(mut store) => {
            // A failed write leaves the findings as they are: the covers that the run
            // found stand.
            let _ = append_settled(&mut store, settle);
            (state, message)
        }
        Err(_) if state == JobState::Failed => (state, message),
        Err(e) => (JobState::Failed, Some(e.message)),
    };
    slot.finish(state, message);
}

fn look_at_each(
    slot: &Slot,
    context: &Context,
    books: &[BookId],
    start: usize,
    run: &Mutex<Run>,
    settle: &mut Vec<Event>,
) -> (JobState, Option<String>) {
    let started = Instant::now();
    for (index, &book) in books.iter().enumerate().skip(start) {
        if !slot.go_on() {
            return (JobState::Stopped, None);
        }
        let title = match lock_store(&context.store) {
            Ok(store) => store
                .cache()
                .book(book, store.blobs())
                .ok()
                .flatten()
                .map(|d| d.row.title),
            Err(e) => return (JobState::Failed, Some(e.message)),
        };
        slot.update(|job| job.current = title);
        match context.look(book, settle) {
            Ok((change, at_start)) => {
                let mut run = run.lock();
                run.files.insert(book, (change.found.clone(), at_start));
                run.found.changes.push(change);
            }
            Err(Stay::Kept(title, reason)) => run.lock().found.kept.push(KeptCover {
                book,
                title,
                reason,
            }),
            // The covers that the run found before the fault stay for the review.
            Err(Stay::Fault(fault)) => return (JobState::Failed, Some(fault.message())),
        }
        let done = index + 1;
        let elapsed = started.elapsed().as_secs_f64();
        slot.update(|job| {
            job.done = done as u32;
            job.percent = (done * 100 / books.len()) as u8;
            let left = (books.len() - done) as f64 * elapsed / (done - start) as f64;
            job.seconds_left = Some(left.ceil() as u64);
        });
    }
    (JobState::Done, None)
}

/// The metadata sources of a paced job ("Find better covers", "Fetch missing details"):
/// they ask Open Library at most once each [`PACE`].
pub(crate) struct Paced {
    pub sources: Vec<Arc<dyn ryn_metadata::MetadataSource>>,
    pub http: Arc<dyn ryn_http::HttpClient>,
    /// The name of each source by its ID.
    pub names: HashMap<String, String>,
}

impl dyn DetailsHost + '_ {
    /// Sets the time between two requests to Open Library during "Find better covers"
    /// and "Fetch missing details". Tests use it to run without the wait.
    #[doc(hidden)]
    pub fn set_cover_pace(&self, pace: Duration) {
        *self.details_fields().found_covers.pace.lock() = Some(pace);
    }

    /// The metadata sources of a paced job, over one paced HTTP client.
    pub(crate) fn paced(&self) -> Paced {
        let pace = self
            .details_fields()
            .found_covers
            .pace
            .lock()
            .unwrap_or(PACE);
        let http: Arc<dyn ryn_http::HttpClient> =
            Arc::new(ryn_metadata::Paced::new(self.http(), pace));
        let sources = self
            .metadata_sources()
            .iter()
            .map(|s| s.with_http(http.clone()))
            .collect();
        let names = self
            .metadata_sources()
            .iter()
            .map(|s| (s.id().to_owned(), s.name().to_owned()))
            .collect();
        Paced {
            sources,
            http,
            names,
        }
    }

    pub fn begin_find_covers(&self, library: &LibraryId, books: &[BookId]) -> ApiResult<Job> {
        if books.is_empty() {
            return Err(ApiError::invalid(text!("core-covers-select-books")));
        }
        self.store(library)?;
        let slot = self.add_job(JobKind::FindCovers, library, books.len() as u32)?;
        let job = slot.snapshot();
        let found = FoundCovers {
            job: Some(job.id),
            books: books.len() as u32,
            ..FoundCovers::default()
        };
        self.spawn_find_covers(slot, books.to_vec(), found, HashMap::new())?;
        Ok(job)
    }

    /// Goes on with a run of "Find better covers" that another core handed over: after
    /// the books that it looked at, with what it found.
    pub fn continue_find_covers(
        &self,
        slot: Arc<Slot>,
        books: Vec<BookId>,
        found: FoundCovers,
        files: Vec<(BookId, PathBuf, Option<PathBuf>)>,
    ) -> ApiResult<()> {
        let files = files
            .into_iter()
            .map(|(book, file, at_start)| (book, (file, at_start)))
            .collect();
        self.spawn_find_covers(slot, books, found, files)
    }

    /// Runs "Find better covers" of `slot` on its own thread, from the book after the
    /// books done (`Job::done`). The run can move to another core.
    fn spawn_find_covers(
        &self,
        slot: Arc<Slot>,
        books: Vec<BookId>,
        found: FoundCovers,
        files: HashMap<BookId, (PathBuf, Option<PathBuf>)>,
    ) -> ApiResult<()> {
        let job = slot.snapshot();
        let library = job.library.clone();
        let Paced {
            sources,
            http,
            names,
        } = self.paced();
        let context = Context {
            store: self.store(&library)?,
            sources,
            http,
            names,
            cache_root: self.paths().cache_root.clone(),
            thumbs: self.paths().cover_thumbs(&library, crate::covers::GRID),
            detail: self.detail_reader(),
        };
        let found = Arc::new(Mutex::new(Run {
            library,
            found: FoundCovers {
                job: Some(job.id),
                ..found
            },
            files,
        }));
        self.details_fields()
            .found_covers
            .runs
            .lock()
            .insert(job.id, found.clone());
        let books = Arc::new(books);
        slot.can_move({
            let books = books.clone();
            let found = found.clone();
            move || {
                let run = found.lock();
                Work::FindCovers {
                    books: books.to_vec(),
                    found: run.found.clone(),
                    files: run
                        .files
                        .iter()
                        .map(|(book, (file, at_start))| (*book, file.clone(), at_start.clone()))
                        .collect(),
                }
            }
        });
        let start = job.done as usize;
        crate::jobs::spawn("ryn-find-covers", slot, move |slot| {
            run(slot, &context, &books, start, &found)
        })?;
        Ok(())
    }

    fn run_of(&self, job: JobId) -> ApiResult<Arc<Mutex<Run>>> {
        self.details_fields()
            .found_covers
            .runs
            .lock()
            .get(&job)
            .cloned()
            // Not UI text: an error for developers: the app names only a run that it started.
            .ok_or_else(|| ApiError::not_found(format!("no run of Find better covers {}", job.0)))
    }

    pub fn found(&self, job: JobId) -> ApiResult<FoundCovers> {
        Ok(self.run_of(job)?.lock().found.clone())
    }

    /// Stores the found covers of `books`. A book whose cover changed since the run keeps
    /// its cover; a book removed since the run is left out. All covers go in one write. A
    /// found cover that is stored and then not used (its book changed meanwhile) stays a
    /// blob that no record names.
    pub fn apply_found(&self, job: JobId, books: &[BookId]) -> ApiResult<u32> {
        let run = self.run_of(job)?;
        let (library, picked) = {
            let run = run.lock();
            let picked: Vec<(BookId, PathBuf, Option<PathBuf>, String)> = run
                .found
                .changes
                .iter()
                .filter(|c| books.contains(&c.book))
                .filter_map(|c| {
                    let (file, at_start) = run.files.get(&c.book)?;
                    Some((c.book, file.clone(), at_start.clone(), c.source.clone()))
                })
                .collect();
            (run.library.clone(), picked)
        };
        let running = self
            .all_jobs()
            .into_iter()
            .any(|j| j.id == job && j.state == JobState::Running);
        if running {
            return Err(ApiError::invalid(text!("core-covers-wait")));
        }
        // The found covers are read and stored as blobs without the library lock: the
        // review can hold every book of the library. A book whose cover changed or that
        // was removed is left out first, so that its found cover is not read.
        let (picked, blobs) = self.with_store(&library, |store| {
            let picked: Vec<_> = picked
                .into_iter()
                .filter(|(book, _, at_start, _)| {
                    self.detail(store, *book)
                        .is_ok_and(|d| d.row.cover_path == *at_start)
                })
                .collect();
            Ok((picked, store.blobs().clone()))
        })?;
        let mut stored = Vec::with_capacity(picked.len());
        for (book, file, at_start, source) in picked {
            let Some(bytes) = read_found(&file)? else {
                continue;
            };
            let extension = file
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("jpg")
                .to_owned();
            let blob = blobs.put_bytes(&bytes, &extension).map_err(store_error)?;
            stored.push((book, at_start, blob, source));
        }
        self.with_store(&library, |store| {
            let mut events = Vec::new();
            let mut count = 0;
            for (book, at_start, blob, source) in stored {
                // The cover may have changed while the found covers were stored: the cover
                // that the other call set stays.
                let Ok(detail) = self.detail(store, book) else {
                    continue;
                };
                if detail.row.cover_path != at_start {
                    continue;
                }
                events.push(Event::CoverSet {
                    book,
                    cover: Some(blob),
                    origin: Some(CoverOrigin::Fetched(source.clone())),
                });
                events.push(Event::MetadataFetched {
                    book,
                    sources: vec![source],
                    at: store.now(),
                });
                count += 1;
            }
            if !events.is_empty() {
                append(store, events)?;
            }
            Ok(count)
        })
    }
}

impl dyn DetailsHost + '_ {
    /// "Fetch a cover" of a Small cover finding (`Backend::fetch_taller_cover`): the
    /// tallest cover of every source, if it is taller than the current cover. Else, if
    /// every source answered, the record that settles the finding, and `None`. It is one
    /// fetch for one book, as "Fetch details", so it does not wait between requests.
    ///
    /// A cover that the user chose gives `None` without a request and without a record: the
    /// Small cover check skips it, and `book cover ID --taller` stores what this call gives.
    /// The cover is read again after the fetch, because the user can choose one meanwhile.
    pub fn fetch_taller_cover_of(
        &self,
        library: &LibraryId,
        book: BookId,
    ) -> ApiResult<Option<CoverImage>> {
        let (query, current) = self.with_store(library, |store| {
            let detail = self.detail(store, book)?;
            let current = Current::of(store, detail.row.cover_path.as_deref(), book)?;
            let query = query_of(&detail, None);
            Ok((query, current))
        })?;
        if current.is_chosen() {
            return Ok(None);
        }
        let sources = self.metadata_sources();
        if sources.is_empty() {
            return Err(ApiError::not_found(text!("core-no-metadata-source")));
        }
        let (merged, errors) = ryn_metadata::fetch_each(sources, self.http().as_ref(), &query)
            .map_err(|e| crate::fetch_errors::metadata_error(&e))?;
        let current = self.current_cover(library, book)?;
        if current.is_chosen() {
            return Ok(None);
        }
        let failure = (!errors.is_empty())
            .then(|| crate::fetch_errors::fetch_error(sources, &merged, &errors));
        let cover = crate::details::lookup(merged, |id| self.source_name(id)).cover;
        if let Some(mut image) = cover
            && current.takes(image.height)
        {
            image.replaces = current.size;
            return Ok(Some(image));
        }
        if let Some(failure) = failure {
            return Err(failure);
        }
        let ids = sources.iter().map(|s| s.id().to_owned()).collect();
        if let Some(event) = settled(book, &current, ids) {
            self.with_store(library, |store| append_settled(store, vec![event]))?;
        }
        Ok(None)
    }
}

#[cfg(test)]
#[path = "better_covers_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "better_covers_damaged_found_cover_tests.rs"]
mod damaged_found_cover_tests;
