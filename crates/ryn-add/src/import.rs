use ryn_text::text;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use ryn_api::{
    ApiError, ApiResult, BookDetail, BookId, CalibreBook, CalibreScan, Format, ImportInto,
    ImportReport, ImportStep, Job, JobKind, JobState, LibraryId, SpinePreview, Timestamp,
    import_library_name,
};
use ryn_formats::comic::ComicScan;
use ryn_host::jobs::{OnCaller, run_on_caller, spawn};
use ryn_host::library_file::{remove_import_mark, write_library_file};
use ryn_host::store::{StoreLock, lock_store, store_error};
use ryn_importer::{CalibreLibrary, ImportError, ScannedBook};
use ryn_match::duplicates::{self, Facts, Keys, MatchIndex};
use ryn_parse::clean::clean_value;
use ryn_store::{BlobStore, Event, Store};
use serde::{Deserialize, Serialize};

use crate::books::SpineReader;
use crate::import_marks::import_marked;
use crate::{AddHost, conversion};

const SECONDS_PER_BOOK: f64 = 0.05;
const COPY_BYTES_PER_SECOND: f64 = 100_000_000.0;
const SECONDS_PER_CONVERSION: f64 = 1.5;

fn estimate(book: &ScannedBook) -> f64 {
    let conversions = book
        .formats
        .iter()
        .filter(|f| **f != Format::Epub && !f.is_comic())
        .count();
    SECONDS_PER_BOOK
        + book.bytes as f64 / COPY_BYTES_PER_SECOND
        + conversions as f64 * SECONDS_PER_CONVERSION
}

pub enum Work {
    Import {
        source: PathBuf,
        at: Timestamp,
        plan: ImportPlan,
    },
}

pub type Slot = ryn_host::jobs::Slot<Work>;

#[derive(Clone, Copy)]
pub struct Hooks {
    pub spine: SpineReader,
    pub spine_event: fn(&BlobStore, BookId, &SpinePreview) -> ApiResult<Event>,
    pub keep_comic_in: fn(&Path, &str, &Path, &ComicScan) -> ApiResult<()>,
    pub detail: fn(&Store, BookId) -> ApiResult<BookDetail>,
}

/// A part of the format of `jobs-to-continue.json`: a change of a field changes that format.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ImportPlan {
    pub offset: u64,
    /// Sorted.
    pub skip: Vec<BookId>,
}

impl ImportPlan {
    fn new(offset: u64, skip: &[BookId]) -> ImportPlan {
        let mut skip = skip.to_vec();
        skip.sort_unstable();
        skip.dedup();
        ImportPlan { offset, skip }
    }

    fn takes(&self, book: &ScannedBook) -> bool {
        self.skip.binary_search(&book.id).is_err()
    }

    fn id(&self, book: &ScannedBook) -> BookId {
        BookId(book.id.0.saturating_add(self.offset))
    }

    fn books<'a>(
        &'a self,
        calibre: &'a CalibreLibrary,
    ) -> impl Iterator<Item = (usize, &'a ScannedBook)> + 'a {
        calibre
            .books()
            .iter()
            .enumerate()
            .filter(|(_, book)| self.takes(book))
    }

    fn count(&self, calibre: &CalibreLibrary) -> u32 {
        self.books(calibre).count() as u32
    }
}

fn calibre_keys(book: &CalibreBook) -> Keys {
    duplicates::keys(&Facts {
        title: &book.title,
        authors: &book.authors,
        language: book.language.as_deref(),
        isbn: book.identifiers.get("isbn").map(String::as_str),
        edition: book.identifiers.get("openlibrary").map(String::as_str),
        work_id: book.identifiers.get("openlibrary_work").map(String::as_str),
        print: None,
        series: book
            .series
            .as_ref()
            .map(|(name, index)| (name.as_str(), *index)),
        volume: None,
        comic: book.comic,
    })
}

/// "Add books" in the same library while the import runs then takes a higher ID.
fn reserve_calibre_ids(
    store: &StoreLock,
    calibre: &CalibreLibrary,
    plan: &ImportPlan,
) -> ApiResult<()> {
    if let Some(highest) = plan.books(calibre).map(|(_, book)| plan.id(book)).max() {
        lock_store(store)?.reserve_book_ids(highest);
    }
    Ok(())
}

fn imported_already(store: &StoreLock, book: BookId) -> ApiResult<bool> {
    let store = lock_store(store)?;
    store.cache().book_id_used(book).map_err(store_error)
}

fn run_import(
    slot: &Slot,
    store: &StoreLock,
    calibre: &CalibreLibrary,
    comics: &Path,
    at: Timestamp,
    plan: &ImportPlan,
    hooks: &Hooks,
) {
    let books: Vec<(usize, &ScannedBook)> = plan.books(calibre).collect();
    let total: f64 = books.iter().map(|(_, book)| estimate(book)).sum();
    let started = Instant::now();
    let mut estimated_done = 0.0;
    // Only the books that this run imports: the time left follows their pace.
    let mut estimated_here = 0.0;
    let blobs = match lock_store(store) {
        Ok(store) => store.blobs().clone(),
        Err(e) => return slot.finish(JobState::Failed, Some(e.message)),
    };
    let so_far = slot.snapshot();
    if so_far.done == 0 && so_far.warnings.is_empty() {
        slot.warn(calibre.warnings().iter().cloned());
    }
    for (step, &(index, book)) in books.iter().enumerate() {
        let id = plan.id(book);
        match imported_already(store, id) {
            Ok(true) => {
                estimated_done += estimate(book);
                slot.update(|job| {
                    job.done = job.done.max(step as u32 + 1);
                    job.percent = ((step + 1) * 100 / books.len()) as u8;
                });
                continue;
            }
            Ok(false) => {}
            Err(e) => return slot.finish(JobState::Failed, Some(e.message)),
        }
        if !slot.go_on() {
            slot.finish(JobState::Stopped, None);
            return;
        }
        #[cfg(any(test, feature = "test-support"))]
        if crate::doors::PANIC_AT_A_BOOK.get() {
            panic!("a defect of the import, for a test");
        }
        slot.update(|job| {
            job.current = Some(book.title.clone());
            job.step = Some(ImportStep::Copying);
        });
        let mut warnings = Vec::new();
        let events = match calibre.book_events_as(index, id, &blobs, at, &mut warnings) {
            Ok(events) => events,
            Err(e) => return slot.finish(JobState::Failed, Some(ApiError::from(e).message)),
        };
        let originals: Vec<(Format, ryn_store::BlobRef)> = events
            .iter()
            .filter_map(|event| match event {
                Event::FormatAdded { format, blob, .. } => Some((*format, blob.clone())),
                _ => None,
            })
            .collect();
        let appended =
            lock_store(store).and_then(|mut store| store.append(events).map_err(store_error));
        if let Err(e) = appended {
            return slot.finish(JobState::Failed, Some(e.message));
        }
        if let Err(e) = keep_file_spine(store, id, &originals, hooks) {
            return slot.finish(JobState::Failed, Some(e.message));
        }
        if let Err(e) = convert_book(slot, store, id, &originals, comics, &mut warnings, hooks) {
            return slot.finish(JobState::Failed, Some(e.message));
        }
        estimated_done += estimate(book);
        estimated_here += estimate(book);
        let elapsed = started.elapsed().as_secs_f64();
        let had_problems = !warnings.is_empty();
        slot.warn(warnings);
        slot.update(|job| {
            job.done = step as u32 + 1;
            job.percent = ((step + 1) * 100 / books.len()) as u8;
            if had_problems {
                job.problem_books += 1;
            }
            if estimated_here > 0.0 {
                let left = (total - estimated_done).max(0.0) * elapsed / estimated_here;
                job.seconds_left = Some(left.ceil() as u64);
            }
        });
    }
    slot.finish(JobState::Done, None);
}

fn keep_file_spine(
    store: &StoreLock,
    book: ryn_api::BookId,
    originals: &[(Format, ryn_store::BlobRef)],
    hooks: &Hooks,
) -> ApiResult<()> {
    let blobs = lock_store(store)?.blobs().clone();
    let Some(spine) = originals
        .iter()
        .filter(|(format, _)| *format == Format::Epub)
        .find_map(|(format, blob)| (hooks.spine)(&blobs.path(blob), *format))
    else {
        return Ok(());
    };
    let event = (hooks.spine_event)(&blobs, book, &spine)?;
    lock_store(store)?
        .append(vec![event])
        .map_err(store_error)?;
    Ok(())
}

fn convert_book(
    slot: &Slot,
    store: &StoreLock,
    book: BookId,
    originals: &[(Format, ryn_store::BlobRef)],
    comics: &Path,
    warnings: &mut Vec<String>,
    hooks: &Hooks,
) -> ApiResult<()> {
    for (format, blob) in originals {
        if format.is_comic() {
            count_comic_pages(store, book, *format, blob, comics, hooks)?;
            continue;
        }
        let (needed, path) = {
            let store = lock_store(store)?;
            let needed = store
                .cache()
                .needs_conversion(book, blob, ryn_convert::CONVERTER_VERSION)
                .map_err(store_error)?;
            (needed, store.blobs().path(blob))
        };
        if !needed {
            continue;
        }
        if *format != Format::Epub {
            slot.update(|job| job.step = Some(ImportStep::Converting(*format)));
        }
        let outcome = conversion::convert_stored(&path)?;
        if let conversion::Outcome::Failed(reason) | conversion::Outcome::Damaged(reason) = &outcome
        {
            let warning = text!(
                "core-job-no-converted-epub",
                book = book.0,
                reason = reason.message()
            );
            warnings.push(warning);
        }
        let blobs = lock_store(store)?.blobs().clone();
        let outcome = conversion::Stored::of(&blobs, outcome)?;
        let mut store = lock_store(store)?;
        if !store
            .cache()
            .needs_conversion(book, blob, ryn_convert::CONVERTER_VERSION)
            .map_err(store_error)?
        {
            continue;
        }
        let events = conversion::events(book, blob, outcome);
        store.append(events).map_err(store_error)?;
    }
    Ok(())
}

fn count_comic_pages(
    store: &StoreLock,
    book: ryn_api::BookId,
    format: Format,
    blob: &ryn_store::BlobRef,
    comics: &Path,
    hooks: &Hooks,
) -> ApiResult<()> {
    let path = lock_store(store)?.blobs().path(blob);
    if ryn_host::blobs::check(&path).is_err() {
        return Ok(());
    }
    let Ok(scan) = ryn_formats::comic::scan(&path, format) else {
        return Ok(());
    };
    // A missing cache file is made again when the comic opens.
    let _ = (hooks.keep_comic_in)(comics, &blob.hash, &path, &scan);
    let mut store = lock_store(store)?;
    if !store.cache().book_exists(book).map_err(store_error)? {
        return Ok(());
    }
    let detail = (hooks.detail)(&store, book)?;
    let mut events: Vec<Event> = crate::books::direction_event(book, &scan)
        .into_iter()
        .collect();
    if detail.page_count.is_none() {
        events.push(Event::PageCountSet {
            book,
            pages: Some(scan.pages.len() as u32),
            estimated: false,
        });
    }
    if !events.is_empty() {
        store.append(events).map_err(store_error)?;
    }
    Ok(())
}

pub fn open_calibre(source: &std::path::Path) -> ApiResult<CalibreLibrary> {
    CalibreLibrary::open(source).map_err(|e| match e {
        ImportError::NotALibrary(_) => ApiError::not_found(text!(
            "core-calibre-not-a-library",
            folder = import_library_name(source)
        )),
        ImportError::TooLarge(..) => {
            log::warn!("{e}");
            ApiError::invalid(text!(
                "core-calibre-too-large",
                folder = import_library_name(source)
            ))
        }
        ImportError::Database(_) | ImportError::Copy(_) if e.fault().is_none() => {
            log::warn!("{e}");
            ApiError::invalid(text!(
                "core-calibre-not-read",
                folder = import_library_name(source)
            ))
        }
        other => ApiError::from(other),
    })
}

fn imported_library_name(free: &dyn Fn(&str) -> bool, source: &Path) -> String {
    let name = source
        .file_name()
        .and_then(|n| clean_value(&n.to_string_lossy()))
        .unwrap_or_else(|| text!("core-calibre-library-name").to_owned());
    if free(name.as_str()) {
        return name;
    }
    let numbered = (2u64..)
        .map(|n| format!("{name} {n}"))
        .find(|candidate| free(candidate.as_str()));
    numbered.unwrap_or(name)
}

impl dyn AddHost + '_ {
    fn calibre_source(&self, source: Option<PathBuf>) -> ApiResult<PathBuf> {
        if self.sandboxed() && source.is_none() {
            return Err(ApiError::invalid(text!("core-calibre-choose-folder")));
        }
        let source = source.unwrap_or_else(|| self.default_calibre_library());
        self.open_access(&source);
        Ok(source)
    }

    pub fn scan(&self, source: Option<PathBuf>) -> ApiResult<CalibreScan> {
        let source = self.calibre_source(source)?;
        let calibre = open_calibre(&source)?;
        let seconds: f64 = calibre.books().iter().map(estimate).sum();
        let mut list = calibre.list();
        for (book, scanned) in list.iter_mut().zip(calibre.books()) {
            book.seconds = estimate(scanned);
        }
        Ok(CalibreScan {
            books: calibre.books().len() as u32,
            bytes: calibre.bytes(),
            seconds: (seconds.ceil() as u64).max(1),
            source,
            list,
        })
    }

    pub fn match_calibre(
        &self,
        library: &LibraryId,
        books: &[CalibreBook],
    ) -> ApiResult<Vec<bool>> {
        let (rows, uuids) = self.with_store(library, |store| {
            let rows = store.cache().health_rows().map_err(store_error)?;
            let uuids = store
                .cache()
                .extra_values(ryn_importer::CALIBRE_UUID)
                .map_err(store_error)?;
            Ok((rows, uuids))
        })?;
        let present: HashSet<BookId> = rows.iter().map(|row| row.id).collect();
        let uuids: HashSet<String> = uuids
            .into_iter()
            .filter(|(book, _)| present.contains(book))
            .map(|(_, uuid)| uuid)
            .collect();
        let index = MatchIndex::new(&rows);
        Ok(books
            .iter()
            .map(|book| {
                book.uuid.as_ref().is_some_and(|uuid| uuids.contains(uuid))
                    || index.find(&calibre_keys(book)).is_some()
            })
            .collect())
    }

    fn import_target(&self, into: &ImportInto) -> ApiResult<(ryn_api::LibraryInfo, u64)> {
        match into {
            ImportInto::NewLibrary(name) => Ok((self.create_library_marked(name, true)?, 0)),
            ImportInto::Library(id) => {
                let info = self.library(id)?;
                let highest =
                    self.with_store(id, |store| store.highest_book_id().map_err(store_error))?;
                Ok((info, highest))
            }
        }
    }

    pub fn begin_import(
        &self,
        source: Option<PathBuf>,
        into: &ImportInto,
        skip: &[BookId],
    ) -> ApiResult<Job> {
        let source = self.calibre_source(source)?;
        let calibre = open_calibre(&source)?;
        let (library, offset) = self.import_target(into)?;
        let plan = ImportPlan::new(offset, skip);
        self.start_import_job(&library.id, calibre, source, plan)
            .map_err(|error| match into {
                ImportInto::NewLibrary(_) => self.undo_new_library(&library.id, error),
                ImportInto::Library(_) => error,
            })
    }

    fn start_import_job(
        &self,
        library: &LibraryId,
        calibre: CalibreLibrary,
        source: PathBuf,
        plan: ImportPlan,
    ) -> ApiResult<Job> {
        let store = self.store(library)?;
        reserve_calibre_ids(&store, &calibre, &plan)?;
        let slot = self.add_job(JobKind::Import, library, plan.count(&calibre))?;
        let at = self.clock().now();
        self.spawn_import(slot, store, calibre, source, at, plan)
    }

    /// A library that stayed with its mark would go at the next start, with the books that the user
    /// added to it meanwhile.
    fn undo_new_library(&self, library: &LibraryId, error: ApiError) -> ApiError {
        // Before the removal: a removed folder looks gone to the probe.
        let error = self.refine_store_error(library, error);
        self.remove_unfinished_library(library);
        error
    }

    fn spawn_import(
        &self,
        slot: Arc<Slot>,
        store: Arc<StoreLock>,
        calibre: CalibreLibrary,
        source: PathBuf,
        at: Timestamp,
        plan: ImportPlan,
    ) -> ApiResult<Job> {
        let job = slot.snapshot();
        let id = job.library.clone();
        // An import that another process handed over takes the mark with the ID of this process: if
        // this process stops, the next start undoes the import.
        let marked = self.library(&id).and_then(|info| {
            if import_marked(&info.data_folder)? {
                write_library_file(&info.data_folder, &id, true)?;
            }
            Ok(info.data_folder)
        });
        let folder = match marked {
            Ok(folder) => folder,
            Err(e) => {
                slot.finish(JobState::Failed, Some(e.message.clone()));
                return Err(e);
            }
        };
        let comics = self.comics_folder(&job.library);
        let moved = plan.clone();
        slot.can_move(move || Work::Import {
            source: source.clone(),
            at,
            plan: moved.clone(),
        });
        // The mark goes before the list shows the end, so a stop after "done" never undoes the
        // import at the next start. An import that this process handed over keeps the mark
        // (`Slot::at_end`).
        slot.at_end(move |_| remove_import_mark(&folder, &id));
        let hooks = self.import_hooks();
        spawn("ryn-import", slot, move |slot| {
            run_import(slot, &store, &calibre, &comics, at, &plan, &hooks);
        })?;
        Ok(job)
    }

    pub fn continue_import(
        &self,
        slot: Arc<Slot>,
        source: PathBuf,
        at: Timestamp,
        plan: ImportPlan,
    ) -> ApiResult<()> {
        let library = slot.snapshot().library;
        let source = self.calibre_source(Some(source))?;
        let calibre = open_calibre(&source)?;
        let store = self.store(&library)?;
        reserve_calibre_ids(&store, &calibre, &plan)?;
        slot.update(|job| job.total = plan.count(&calibre));
        self.spawn_import(slot, store, calibre, source, at, plan)?;
        Ok(())
    }

    pub fn import_now(&self, source: Option<PathBuf>) -> ApiResult<ImportReport> {
        let source = self.calibre_source(source)?;
        let calibre = open_calibre(&source)?;
        let library =
            self.create_library_with(true, &mut |free| Ok(imported_library_name(free, &source)))?;
        let ready = self.store(&library.id).and_then(|store| {
            reserve_calibre_ids(&store, &calibre, &ImportPlan::default())?;
            let slot =
                self.add_job_on_caller(JobKind::Import, &library.id, calibre.books().len() as u32)?;
            Ok((store, slot))
        });
        let (store, slot) = match ready {
            Ok(ready) => ready,
            Err(error) => return Err(self.undo_new_library(&library.id, error)),
        };
        let _running = OnCaller(slot.clone());
        // An import that failed or that the user stopped keeps its mark until the call removes the
        // library: if the removal fails, the next start removes it.
        let (folder, id) = (library.data_folder.clone(), library.id.clone());
        slot.at_end(move |state| match state {
            JobState::Done => write_library_file(&folder, &id, false),
            _ => Ok(()),
        });
        let comics = self.comics_folder(&library.id);
        let at = self.clock().now();
        let hooks = self.import_hooks();
        run_on_caller(&slot, |slot| {
            run_import(
                slot,
                &store,
                &calibre,
                &comics,
                at,
                &ImportPlan::default(),
                &hooks,
            )
        });
        let job = slot.snapshot();
        if job.state != JobState::Done {
            let message = job
                .message
                .unwrap_or_else(|| text!("core-import-stopped").into());
            return Err(self.undo_new_library(&library.id, ApiError::other(message)));
        }
        Ok(ImportReport {
            library,
            source,
            books_imported: job.done,
            warnings: job.warnings,
        })
    }
}

#[cfg(all(test, unix))]
#[path = "import_comic_blob_links_and_pipes_tests.rs"]
mod comic_blob_links_and_pipes_tests;

#[cfg(test)]
#[path = "import_folder_by_name_tests.rs"]
mod folder_by_name_tests;

#[cfg(test)]
#[path = "import_comic_removed_meanwhile_tests.rs"]
mod comic_removed_meanwhile_tests;
