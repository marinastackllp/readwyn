//! "Import from calibre" (`docs/features.md` row 1): the scan of a calibre library, the match
//! of its books against a library, the plan of the IDs, and the import of each book, as a job
//! of the job list of the host (`ryn_host::jobs`). The marks of an import that has not ended
//! are in `import_marks`.
//!
//! An import stores one book at a time. It takes the library lock only to append the
//! records of a book, so the books show in the library as they arrive, and the library
//! stays usable.

use ryn_text::text;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use ryn_api::{
    ApiError, ApiResult, BookDetail, BookId, CalibreBook, CalibreScan, Format, ImportInto,
    ImportReport, ImportStep, Job, JobKind, JobState, LibraryId, SpinePreview, Timestamp,
};
use ryn_formats::comic::ComicScan;
use ryn_host::jobs::{OnCaller, run_on_caller, spawn};
use ryn_host::library_file::{remove_import_mark, write_library_file};
use ryn_host::store::{StoreLock, lock_store, store_error};
use ryn_importer::{CalibreLibrary, ScannedBook};
use ryn_match::duplicates::{self, Facts, Keys, MatchIndex};
use ryn_parse::clean::clean_value;
use ryn_store::{BlobStore, Event, Store};
use serde::{Deserialize, Serialize};

use crate::books::SpineReader;
use crate::import_marks::import_marked;
use crate::{AddHost, conversion};

/// The estimate of an import: a fixed time for each book, the copy of its bytes, and the
/// conversion of each file in another format than EPUB.
const SECONDS_PER_BOOK: f64 = 0.05;
const COPY_BYTES_PER_SECOND: f64 = 100_000_000.0;
const SECONDS_PER_CONVERSION: f64 = 1.5;

fn estimate(book: &ScannedBook) -> f64 {
    // A comic does not convert (`Cache::files_to_convert`).
    let conversions = book
        .formats
        .iter()
        .filter(|f| **f != Format::Epub && !f.is_comic())
        .count();
    SECONDS_PER_BOOK
        + book.bytes as f64 / COPY_BYTES_PER_SECOND
        + conversions as f64 * SECONDS_PER_CONVERSION
}

/// What an import needs to start again in another core where it stopped. `ryn-core` keeps it
/// as the variant of the same name of its `jobs::Work`.
pub enum Work {
    /// An import from the calibre library in `source`. Each book takes the time `at`.
    /// `plan` gives the books that the import stores and their IDs.
    Import {
        source: PathBuf,
        at: Timestamp,
        plan: ImportPlan,
    },
}

/// A job of the list of the host, as the import names it.
pub type Slot = ryn_host::jobs::Slot<Work>;

/// The calls of the job thread of an import into the other areas: function pointers, because
/// the thread runs without the core.
#[derive(Clone, Copy)]
pub struct Hooks {
    /// The spine image of a book file (`blob_file_spine` of `ryn-spines`).
    pub spine: SpineReader,
    /// The record of the spine image of a book (`spine_event` of `ryn-spines`).
    pub spine_event: fn(&BlobStore, BookId, &SpinePreview) -> ApiResult<Event>,
    /// Keeps the page list and the reading copy of a comic in the comic cache folder of its
    /// library (`keep_comic_in` of `ryn-reading`).
    pub keep_comic_in: fn(&Path, &str, &Path, &ComicScan) -> ApiResult<()>,
    /// The detail of a book of a store (`Core::detail`).
    pub detail: fn(&Store, BookId) -> ApiResult<BookDetail>,
}

/// Which books of a calibre library an import stores, and the ID of each. The import stores
/// each book that the user did not leave out: a book that the library has already comes in
/// as another copy. The plan is a part of the format of `jobs-to-continue.json` (`Work::Import`
/// of `crates/ryn-core/src/jobs.rs`): a change of a field changes that format.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ImportPlan {
    /// The number that the import adds to each calibre book ID: 0 in a new library and in
    /// a library that never had a book, else the highest book ID of the library.
    pub offset: u64,
    /// The calibre IDs of the books that the user left out, sorted.
    pub skip: Vec<BookId>,
}

impl ImportPlan {
    fn new(offset: u64, skip: &[BookId]) -> ImportPlan {
        let mut skip = skip.to_vec();
        skip.sort_unstable();
        skip.dedup();
        ImportPlan { offset, skip }
    }

    /// True if the import stores `book`.
    fn takes(&self, book: &ScannedBook) -> bool {
        self.skip.binary_search(&book.id).is_err()
    }

    /// The ID of `book` in the library.
    fn id(&self, book: &ScannedBook) -> BookId {
        BookId(book.id.0.saturating_add(self.offset))
    }

    /// The books that the import stores, with their index in [`CalibreLibrary::books`].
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

/// The match keys of a calibre book (`match_calibre`).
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

/// Keeps the book IDs of the books of the import ([`ImportPlan::id`]): "Add books" in the
/// same library while the import runs takes a higher ID, so an imported book never takes
/// the place of an added one.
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

/// True if the library has the book `book` of the import: an import that goes on after a
/// hand-over skips it. A book of the import has the ID that its plan gives
/// ([`reserve_calibre_ids`]).
fn imported_already(store: &StoreLock, book: BookId) -> ApiResult<bool> {
    let store = lock_store(store)?;
    Ok(store
        .cache()
        .book(book, store.blobs())
        .map_err(store_error)?
        .is_some())
}

/// Imports the books of `calibre` that `plan` takes into `store`, one at a time, with the
/// IDs of `plan`, and converts each book in an older format to EPUB 3. It stops after the
/// current book if the job is stopped. It skips a book that the library has already: the
/// import goes on after a hand-over. `comics` is the comic cache folder of the library.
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
    // The estimate of the books that this run imports: the time left follows their pace.
    let mut estimated_here = 0.0;
    let blobs = match lock_store(store) {
        Ok(store) => store.blobs().clone(),
        Err(e) => return slot.finish(JobState::Failed, Some(e.message)),
    };
    // The warnings of the scan, about the whole library, come first. An import that goes on
    // after a hand-over has them already.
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
        // The files go to the blobs without the library lock.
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
            // A book with several problems counts once.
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

/// Keeps the spine image of the first EPUB of a book that arrived, as "Add books" does
/// (`docs/storage.md`, "The spine image of a book"). The file is read without the library
/// lock.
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

/// Converts the originals of a book that arrived. The conversion runs without the
/// library lock. A file that does not convert adds a warning to `warnings`, the warnings
/// of the book.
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
        // The converted EPUB 3 becomes a blob without the library lock.
        let blobs = lock_store(store)?.blobs().clone();
        let outcome = conversion::Stored::of(&blobs, outcome)?;
        let mut store = lock_store(store)?;
        // The conversion of a library selection may have converted the file meanwhile.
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

/// Gives an imported comic the page count of its archive, if calibre gave none, and the reading
/// direction of its `ComicInfo.xml` (`direction_event`): the rest of its metadata comes from
/// calibre. It keeps its page list and the reading copy of a CB7 or a CBT in `comics`, so the first
/// open does not wait for the copy. The scan and the copy run without the library lock. A comic
/// that does not scan keeps no page count.
fn count_comic_pages(
    store: &StoreLock,
    book: ryn_api::BookId,
    format: Format,
    blob: &ryn_store::BlobRef,
    comics: &Path,
    hooks: &Hooks,
) -> ApiResult<()> {
    let path = lock_store(store)?.blobs().path(blob);
    // A blob that is a link, a pipe, or a device is not read: the comic keeps no page
    // count (`ryn_host::blobs`).
    if ryn_host::blobs::check(&path).is_err() {
        return Ok(());
    }
    let Ok(scan) = ryn_formats::comic::scan(&path, format) else {
        return Ok(());
    };
    // A missing cache file is made again when the comic opens.
    let _ = (hooks.keep_comic_in)(comics, &blob.hash, &path, &scan);
    let mut store = lock_store(store)?;
    let detail = (hooks.detail)(&store, book)?;
    let mut events: Vec<Event> = crate::books::direction_event(book, &scan)
        .into_iter()
        .collect();
    if detail.page_count.is_none() {
        events.push(Event::PageCountSet {
            book,
            pages: Some(scan.pages.len() as u32),
        });
    }
    if !events.is_empty() {
        store.append(events).map_err(store_error)?;
    }
    Ok(())
}

fn open_calibre(source: &std::path::Path) -> ApiResult<CalibreLibrary> {
    CalibreLibrary::open(source).map_err(|e| match e {
        ryn_importer::ImportError::NotALibrary(_) => ApiError::not_found(text!(
            "core-calibre-not-a-library",
            folder = source.display().to_string()
        )),
        other => ApiError::from(other),
    })
}

/// The name of the library that `import_now` makes from the calibre folder
/// `source`: the name of the folder under the clean text rule (`docs/security.md`,
/// "Clean text"), else the default name. If another library has that name (`free` says
/// which names are free), the name
/// gets the first free number: "Calibre Library 2". The folder comes from outside: its
/// name can hide characters or be the name of a library of the app.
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
    /// The calibre library folder of a call: `source`, or the default location. In the
    /// App Sandbox, the user must select the folder.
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

    /// For each book of `books`, true if the library `library` has it
    /// ([`ryn_api::calls::LibraryCalls::calibre_matches`]): a book with its calibre UUID
    /// (an earlier import of the same calibre library), or a book that it matches by its
    /// details at the strength "Same edition" or "Same book, other edition"
    /// (`docs/library/health.md`, "Match strengths"). A removed book does not count.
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

    /// The library of an import, and the number that the import adds to each calibre book ID: 0 in
    /// a new library and in a library that never had a book, where each book keeps its calibre ID;
    /// else the highest book ID of the library, so each book gets a new ID after it.
    fn import_target(&self, into: &ImportInto) -> ApiResult<(ryn_api::LibraryInfo, u64)> {
        match into {
            ImportInto::NewLibrary(name) => Ok((self.create_library_marked(name, true)?, 0)),
            ImportInto::Library(id) => {
                let info = self.library(id)?;
                // The highest book ID survives compaction: a library whose books were
                // all removed and compacted had books, and its IDs stay used.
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

    /// The steps of [`Self::begin_import`] after its library is there.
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

    /// Removes the new library `library` of an import that failed with `error`, and gives the
    /// error for the user. A library that stayed with its mark would go at the next start,
    /// with the books that the user added to it meanwhile (`undo_unfinished_imports`).
    fn undo_new_library(&self, library: &LibraryId, error: ApiError) -> ApiError {
        // The probe of the folders runs before the removal: a removed folder looks gone.
        let error = self.refine_store_error(library, error);
        self.remove_unfinished_library(library);
        error
    }

    /// Runs the import of `slot` on its own thread. The job can move to another core.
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
        // The new library of an import keeps the mark of an import that has not ended
        // (`LibraryFile::importing`). An import that another process handed over
        // takes the mark with the ID of this process: if this process stops, the next
        // start undoes the import. An identity file that does not read fails the job with
        // its fault: the mark is not known.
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
        // The import ends in this process (done, stopped by the user, or failed): the books
        // that arrived stay, and the mark goes before the list shows the end, so a stop after
        // "done" never undoes the import at the next start. An import that this process
        // handed over stays running in the list and keeps the mark: it goes on in the process
        // that takes the libraries (`Slot::at_end`). The mark goes whatever the read at the
        // start gave: a library without the mark stays as it is. If the write fails, the mark
        // goes before the next change of the library (`remove_import_mark`).
        slot.at_end(move |_| remove_import_mark(&folder, &id));
        let hooks = self.import_hooks();
        spawn("ryn-import", slot, move |slot| {
            run_import(slot, &store, &calibre, &comics, at, &plan, &hooks);
        })?;
        Ok(job)
    }

    /// Goes on with an import that another core handed over. The books that arrived are
    /// in the library: the import skips them.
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

    /// The import of [`ryn_api::calls::LibraryCalls::import_calibre`]: a job that the call
    /// waits for.
    pub fn import_now(&self, source: Option<PathBuf>) -> ApiResult<ImportReport> {
        let source = self.calibre_source(source)?;
        let calibre = open_calibre(&source)?;
        // The free name is chosen under the lock of the creation: two imports of one folder
        // at once take two names (`Core::create_library_with`).
        let library =
            self.create_library_with(true, &mut |free| Ok(imported_library_name(free, &source)))?;
        // A step that fails before the import runs removes the new library, as a failed
        // import does.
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
        // The call ends its job when it returns, also after the removal of the library.
        let _running = OnCaller(slot.clone());
        // An import that is done removes its mark before the list shows the end
        // (`Slot::at_end`). If the mark does not go, the job fails with the fault, and the
        // call undoes the import below, as the next start would undo it. An import that
        // failed or that the user stopped keeps its mark until the call removes the library:
        // if the removal fails, the next start removes it.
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
