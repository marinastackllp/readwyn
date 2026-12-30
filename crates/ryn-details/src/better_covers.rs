use ryn_text::text;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use parking_lot::Mutex;
use ryn_api::{
    ApiError, ApiResult, AppliedFound, BookDetail, BookId, CoverChange, CoverImage, CoverKept,
    CoverOrigin, CoverSize, FoundCovers, Job, JobId, JobKind, JobState, KeptCover, LibraryId,
};
use ryn_host::shared_work::END_STAYS;
use ryn_store::{Event, Store};

use crate::config::io_error;
use crate::found_details::query_of;
use crate::jobs::{Slot, Work};
use crate::{DetailsHost, StoreLock, append, lock_store, store_error};

/// The Covers API of Open Library asks apps not to download in bulk.
pub(crate) const PACE: Duration = Duration::from_secs(1);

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

    fn is_chosen(&self) -> bool {
        self.origin.as_ref().is_some_and(CoverOrigin::is_chosen)
    }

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
    files: HashMap<BookId, (PathBuf, Option<PathBuf>)>,
}

#[derive(Default)]
pub(crate) struct Runs {
    runs: Mutex<HashMap<JobId, Arc<Mutex<Run>>>>,
    pace: Mutex<Option<Duration>>,
}

pub fn found_folder(cache_root: &Path) -> PathBuf {
    cache_root.join("found-covers")
}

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

pub(crate) fn read_found(file: &Path) -> ApiResult<Option<Vec<u8>>> {
    match std::fs::read(file) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(io_error(file, e)),
    }
}

struct Context {
    store: Arc<StoreLock>,
    sources: Vec<Arc<dyn ryn_metadata::MetadataSource>>,
    http: Arc<dyn ryn_http::HttpClient>,
    names: HashMap<String, String>,
    cache_root: PathBuf,
    thumbs: PathBuf,
    detail: fn(&Store, BookId) -> ApiResult<BookDetail>,
}

impl Context {
    fn name(&self, id: &str) -> String {
        self.names.get(id).cloned().unwrap_or_else(|| id.to_owned())
    }

    fn source_ids(&self) -> Vec<String> {
        self.sources.iter().map(|s| s.id().to_owned()).collect()
    }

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
        let (mut merged, mut errors) =
            ryn_metadata::fetch_each(&self.sources, self.http.as_ref(), &query)
                .map_err(|e| Stay::of_fetch(&e, &title, CoverKept::Failed))?;
        errors.append(&mut merged.failed_larger_covers);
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
            let reason = match errors.is_empty() {
                true => CoverKept::NoTaller,
                false => failed(&crate::fetch_errors::failures(&errors)),
            };
            return Err(Stay::Kept(title, reason));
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

pub(crate) enum Stay<R> {
    Kept(String, R),
    Fault(ryn_api::fault::Fault),
}

impl<R> From<(String, R)> for Stay<R> {
    fn from((title, reason): (String, R)) -> Stay<R> {
        Stay::Kept(title, reason)
    }
}

impl<R> Stay<R> {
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

fn run(slot: &Slot, context: &Context, books: &[BookId], start: usize, run: &Mutex<Run>) {
    let mut settle = Vec::new();
    let (state, message) = look_at_each(slot, context, books, start, run, &mut settle);
    let (state, message) = match lock_store(&context.store) {
        Ok(mut store) => {
            // If the write fails, the found covers still stand.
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

pub(crate) struct Paced {
    pub sources: Vec<Arc<dyn ryn_metadata::MetadataSource>>,
    pub http: Arc<dyn ryn_http::HttpClient>,
    pub names: HashMap<String, String>,
}

impl dyn DetailsHost + '_ {
    #[doc(hidden)]
    pub fn set_cover_pace(&self, pace: Duration) {
        *self.details_fields().found_covers.pace.lock() = Some(pace);
    }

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
        if slot.snapshot().state != JobState::Running {
            self.keep_run(&slot, books, found, files);
            return Ok(());
        }
        self.spawn_find_covers(slot, books, found, files)
    }

    fn keep_run(
        &self,
        slot: &Arc<Slot>,
        books: Vec<BookId>,
        found: FoundCovers,
        files: HashMap<BookId, (PathBuf, Option<PathBuf>)>,
    ) -> (Arc<Vec<BookId>>, Arc<Mutex<Run>>) {
        let job = slot.snapshot();
        let found = Arc::new(Mutex::new(Run {
            library: job.library,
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
        (books, found)
    }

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
        let (books, found) = self.keep_run(&slot, books, found, files);
        let start = job.done as usize;
        crate::jobs::spawn("ryn-find-covers", slot, move |slot| {
            run(slot, &context, &books, start, &found)
        })?;
        Ok(())
    }

    /// Call it only when each kept run is in memory: a kept run still needs its files.
    pub fn sweep_found_covers(&self) {
        let fields = self.details_fields();
        let mut needed = fields.found_details.cover_files();
        for run in fields.found_covers.runs.lock().values() {
            needed.extend(run.lock().files.values().map(|(file, _)| file.clone()));
        }
        let Ok(entries) = std::fs::read_dir(found_folder(&self.paths().cache_root)) else {
            return;
        };
        for file in entries.flatten() {
            let written = file.metadata().and_then(|data| data.modified()).ok();
            let age = written.and_then(|time| time.elapsed().ok());
            if age.is_some_and(|age| age >= END_STAYS) && !needed.contains(&file.path()) {
                let _ = ryn_api::fs_retry::remove_file(&file.path());
            }
        }
    }

    fn run_of(&self, job: JobId) -> ApiResult<Arc<Mutex<Run>>> {
        self.details_fields()
            .found_covers
            .runs
            .lock()
            .get(&job)
            .cloned()
            // Not UI text: an error for developers: the app names only a run of the job list.
            .ok_or_else(|| ApiError::not_found(format!("no run of Find better covers {}", job.0)))
    }

    pub fn found(&self, job: JobId) -> ApiResult<FoundCovers> {
        Ok(self.run_of(job)?.lock().found.clone())
    }

    pub fn apply_found(&self, job: JobId, books: &[BookId]) -> ApiResult<AppliedFound> {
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
        // Read and store the covers without the library lock: the review can hold every book of the
        // library.
        let mut applied = AppliedFound::default();
        let (picked, blobs) = self.with_store(&library, |store| {
            let mut unchanged = Vec::with_capacity(picked.len());
            for pick in picked {
                match self.detail(store, pick.0) {
                    Ok(detail) if detail.row.cover_path == pick.2 => unchanged.push(pick),
                    Ok(_) => applied.changed_since += 1,
                    Err(_) => {}
                }
            }
            Ok((unchanged, store.blobs().clone()))
        })?;
        let mut stored = Vec::with_capacity(picked.len());
        for (book, file, at_start, source) in picked {
            let Some(bytes) = read_found(&file)? else {
                applied.covers_gone += 1;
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
            for (book, at_start, blob, source) in stored {
                // The cover may have changed while the found covers were stored.
                let Ok(detail) = self.detail(store, book) else {
                    continue;
                };
                if detail.row.cover_path != at_start {
                    applied.changed_since += 1;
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
                applied.saved += 1;
            }
            if !events.is_empty() {
                append(store, events)?;
            }
            Ok(applied)
        })
    }
}

impl dyn DetailsHost + '_ {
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
        let (mut merged, mut errors) =
            ryn_metadata::fetch_each(sources, self.http().as_ref(), &query)
                .map_err(|e| crate::fetch_errors::metadata_error(&e))?;
        errors.append(&mut merged.failed_larger_covers);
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
