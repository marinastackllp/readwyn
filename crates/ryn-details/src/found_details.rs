use ryn_text::text;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use parking_lot::Mutex;
use ryn_api::health::{
    DetailField, DetailsChange, DetailsKept, FieldPick, FoundDetails, FoundField, FoundValue,
    KeptDetails,
};
use ryn_api::{
    ApiError, ApiResult, AppliedFound, BookDetail, BookEdit, BookId, CoverImage, CoverOrigin,
    CoverSize, FetchReport, Job, JobId, JobKind, JobState, LibraryId, MetadataLookup,
};
use ryn_store::{Event, Store};

use crate::better_covers::{self, Paced, Stay, keep_found, read_found};
use crate::jobs::{Slot, Work};
use crate::{DetailsHost, StoreLock, append, details, fetch_errors, lock_store, store_error};

struct Run {
    library: LibraryId,
    found: FoundDetails,
}

type BooksToLookAt = Arc<Vec<(BookId, Vec<DetailField>)>>;

#[derive(Default)]
pub(crate) struct Runs(Mutex<HashMap<JobId, Arc<Mutex<Run>>>>);

impl Runs {
    pub(crate) fn cover_files(&self) -> HashSet<PathBuf> {
        let mut files = HashSet::new();
        for run in self.0.lock().values() {
            let run = run.lock();
            let fields = run.found.changes.iter().flat_map(|change| &change.fields);
            files.extend(fields.filter_map(|found| match &found.value {
                FoundValue::Cover { file, .. } => Some(file.clone()),
                _ => None,
            }));
        }
        files
    }
}

struct Context {
    store: Arc<StoreLock>,
    paced: Paced,
    cache_root: PathBuf,
    thumbs: PathBuf,
    detail: fn(&Store, BookId) -> ApiResult<BookDetail>,
}

pub(crate) fn query_of(
    detail: &BookDetail,
    typed: Option<&ryn_api::FetchQuery>,
) -> ryn_metadata::LookupQuery {
    let typed_title = typed
        .map(|t| t.title.trim())
        .filter(|title| !title.is_empty());
    let authors = typed.map_or(&detail.row.authors, |t| &t.authors);
    ryn_metadata::LookupQuery {
        title: typed_title.map_or_else(|| detail.row.title.clone(), str::to_owned),
        authors: ryn_api::details::named_authors(authors).to_vec(),
        identifiers: detail.identifiers.clone(),
    }
}

fn value_of(
    field: DetailField,
    merged: &ryn_metadata::Merged,
    cache_root: &std::path::Path,
) -> ApiResult<Option<(FoundValue, Option<String>)>> {
    let source = |key: &str| merged.field_sources.get(key).cloned();
    Ok(match field {
        DetailField::Cover => match &merged.cover {
            Some(cover) => {
                let image = ryn_covers::checked_image(&cover.bytes)?;
                let file = keep_found(cache_root, &image.bytes, &image.extension)?;
                let size = CoverSize {
                    width: image.width,
                    height: image.height,
                };
                Some((FoundValue::Cover { file, size }, source("cover")))
            }
            None => None,
        },
        DetailField::Description => merged
            .description
            .as_deref()
            .map(ryn_api::details::description_text)
            .filter(|text| !text.trim().is_empty())
            .map(|text| (FoundValue::Text(text), source("description"))),
        DetailField::Isbn => merged
            .identifiers
            .get("isbn")
            .filter(|isbn| !isbn.trim().is_empty())
            // Not UI text: the key of a source of a field.
            .map(|isbn| (FoundValue::Text(isbn.clone()), source("isbn identifier"))),
        DetailField::Genre => (!merged.genres.is_empty())
            .then(|| (FoundValue::Names(merged.genres.clone()), source("genres"))),
        DetailField::Pages => merged
            .page_count
            .filter(|pages| *pages > 0)
            .map(|pages| (FoundValue::Number(pages), source("pages"))),
        DetailField::Publisher | DetailField::Published | DetailField::Language => None,
    })
}

impl Context {
    fn name(&self, id: &str) -> String {
        self.paced
            .names
            .get(id)
            .cloned()
            .unwrap_or_else(|| id.to_owned())
    }

    fn look(
        &self,
        book: BookId,
        missing: &[DetailField],
    ) -> Result<DetailsChange, Stay<DetailsKept>> {
        let failed = |title: &str, message: &str| {
            (title.to_owned(), DetailsKept::Failed(message.to_owned()))
        };
        let detail = {
            let store =
                lock_store(&self.store).map_err(|e| failed(&format!("{book}"), &e.message))?;
            (self.detail)(&store, book).map_err(|e| failed(&format!("{book}"), &e.message))?
        };
        let title = detail.row.title.clone();
        let query = query_of(&detail, None);
        let (merged, errors) =
            ryn_metadata::fetch_each(&self.paced.sources, self.paced.http.as_ref(), &query)
                .map_err(|e| Stay::of_fetch(&e, &title, DetailsKept::Failed))?;
        let why = || crate::fetch_errors::failures(&errors);
        if merged.sources_used.is_empty() {
            let reason = match errors.is_empty() {
                true => DetailsKept::NotFound,
                false => DetailsKept::Failed(why()),
            };
            return Err(Stay::Kept(title, reason));
        }
        let fallback = merged.sources_used.first().cloned().unwrap_or_default();
        let mut fields = Vec::new();
        for field in DetailField::ALL {
            if !missing.contains(&field) {
                continue;
            }
            let Some((value, source)) = value_of(field, &merged, &self.cache_root)
                .map_err(|e| failed(&title, &e.message))?
            else {
                continue;
            };
            let source = source.unwrap_or_else(|| fallback.clone());
            fields.push(FoundField {
                field,
                value,
                source_name: self.name(&source),
                source,
            });
        }
        if fields.is_empty() {
            let reason = match errors.is_empty() {
                true => DetailsKept::NoValues,
                false => DetailsKept::Failed(why()),
            };
            return Err(Stay::Kept(title, reason));
        }
        let thumb = detail.row.cover_path.as_deref().and_then(|path| {
            crate::covers::checked_thumbnail(&self.thumbs, path, crate::covers::GRID)
        });
        Ok(DetailsChange {
            book,
            title,
            authors: detail.row.authors.clone(),
            thumb,
            fields,
        })
    }
}

fn run(
    slot: &Slot,
    context: &Context,
    books: &[(BookId, Vec<DetailField>)],
    start: usize,
    run: &Mutex<Run>,
) {
    let started = Instant::now();
    for (index, (book, missing)) in books.iter().enumerate().skip(start) {
        if !slot.go_on() {
            slot.finish(JobState::Stopped, None);
            return;
        }
        let title = match lock_store(&context.store) {
            Ok(store) => store
                .cache()
                .book(*book, store.blobs())
                .ok()
                .flatten()
                .map(|d| d.row.title),
            Err(e) => return slot.finish(JobState::Failed, Some(e.message)),
        };
        slot.update(|job| job.current = title);
        match context.look(*book, missing) {
            Ok(change) => run.lock().found.changes.push(change),
            Err(Stay::Kept(title, reason)) => run.lock().found.kept.push(KeptDetails {
                book: *book,
                title,
                reason,
            }),
            Err(Stay::Fault(fault)) => {
                slot.finish(JobState::Failed, Some(fault.message()));
                return;
            }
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
    slot.finish(JobState::Done, None);
}

fn found_cover(change: &DetailsChange) -> ApiResult<Option<CoverImage>> {
    for found in &change.fields {
        if let (FoundValue::Cover { file, .. }, DetailField::Cover) = (&found.value, found.field) {
            let Some(bytes) = read_found(file)? else {
                return Ok(None);
            };
            let image = ryn_covers::checked_image(&bytes)?;
            return Ok(Some(CoverImage {
                origin: CoverOrigin::Fetched(found.source.clone()),
                ..image
            }));
        }
    }
    Ok(None)
}

/// The edit does not hold a ticked cover, but it names the source of the cover.
fn edit_of(change: &DetailsChange, fields: &[DetailField]) -> ApiResult<BookEdit> {
    let mut edit = BookEdit::default();
    for found in change.fields.iter().filter(|f| fields.contains(&f.field)) {
        match (&found.value, found.field) {
            (FoundValue::Text(text), DetailField::Description) => {
                edit.description = Some(ryn_metadata::text_html(text))
            }
            (FoundValue::Text(isbn), DetailField::Isbn) => {
                edit.identifiers.insert("isbn".into(), Some(isbn.clone()));
            }
            (FoundValue::Names(genres), DetailField::Genre) => edit.genres = Some(genres.clone()),
            (FoundValue::Number(pages), DetailField::Pages) => edit.page_count = Some(Some(*pages)),
            (FoundValue::Cover { .. }, DetailField::Cover) => {}
            _ => continue,
        }
        if !edit.fetched_from.contains(&found.source) {
            edit.fetched_from.push(found.source.clone());
        }
    }
    Ok(edit)
}

fn health_rows(store: &ryn_store::Store) -> ApiResult<HashMap<u64, ryn_store::HealthRow>> {
    Ok(store
        .cache()
        .health_rows()
        .map_err(store_error)?
        .into_iter()
        .map(|r| (r.id.0, r))
        .collect())
}

impl dyn DetailsHost + '_ {
    pub fn begin_fetch_details(
        &self,
        library: &LibraryId,
        books: Vec<(BookId, Vec<DetailField>)>,
    ) -> ApiResult<Job> {
        self.store(library)?;
        let slot = self.add_job(JobKind::FetchDetails, library, books.len() as u32)?;
        let job = slot.snapshot();
        let found = FoundDetails {
            job: Some(job.id),
            books: books.len() as u32,
            ..FoundDetails::default()
        };
        self.continue_fetch_details(slot, books, found)?;
        Ok(job)
    }

    pub fn continue_fetch_details(
        &self,
        slot: Arc<Slot>,
        books: Vec<(BookId, Vec<DetailField>)>,
        found: FoundDetails,
    ) -> ApiResult<()> {
        let job = slot.snapshot();
        if job.state != JobState::Running {
            self.keep_details_run(&slot, books, found);
            return Ok(());
        }
        let library = job.library.clone();
        let context = Context {
            store: self.store(&library)?,
            paced: self.paced(),
            cache_root: self.paths().cache_root.clone(),
            thumbs: self.paths().cover_thumbs(&library, crate::covers::GRID),
            detail: self.detail_reader(),
        };
        let (books, found) = self.keep_details_run(&slot, books, found);
        let start = job.done as usize;
        crate::jobs::spawn("ryn-fetch-details", slot, move |slot| {
            run(slot, &context, &books, start, &found)
        })?;
        Ok(())
    }

    fn keep_details_run(
        &self,
        slot: &Arc<Slot>,
        books: Vec<(BookId, Vec<DetailField>)>,
        found: FoundDetails,
    ) -> (BooksToLookAt, Arc<Mutex<Run>>) {
        let job = slot.snapshot();
        let found = Arc::new(Mutex::new(Run {
            library: job.library,
            found: FoundDetails {
                job: Some(job.id),
                ..found
            },
        }));
        self.details_fields()
            .found_details
            .0
            .lock()
            .insert(job.id, found.clone());
        let books = Arc::new(books);
        slot.can_move({
            let books = books.clone();
            let found = found.clone();
            move || Work::FetchDetails {
                books: books.to_vec(),
                found: found.lock().found.clone(),
            }
        });
        (books, found)
    }

    fn details_run(&self, job: JobId) -> ApiResult<Arc<Mutex<Run>>> {
        self.details_fields()
            .found_details
            .0
            .lock()
            .get(&job)
            .cloned()
            .ok_or_else(|| {
                // Not UI text: an error for developers: the app names only a run of the job list.
                ApiError::not_found(format!("no run of Fetch missing details {}", job.0))
            })
    }

    pub fn found_details_of(&self, job: JobId) -> ApiResult<FoundDetails> {
        Ok(self.details_run(job)?.lock().found.clone())
    }

    pub fn apply_found_details_of(
        &self,
        job: JobId,
        picks: &[FieldPick],
    ) -> ApiResult<AppliedFound> {
        let run = self.details_run(job)?;
        let running = self
            .all_jobs()
            .into_iter()
            .any(|j| j.id == job && j.state == JobState::Running);
        if running {
            return Err(ApiError::invalid(text!("core-details-wait")));
        }
        let (library, changes) = {
            let run = run.lock();
            (run.library.clone(), run.found.changes.clone())
        };
        let mut ticked: BTreeMap<BookId, Vec<DetailField>> = BTreeMap::new();
        for pick in picks {
            ticked.entry(pick.book).or_default().push(pick.field);
        }
        // Read, check, and store the covers without the library lock.
        let (blobs, cover_books) = self.with_store(&library, |store| {
            let rows = health_rows(store)?;
            let books: Vec<BookId> = changes
                .iter()
                .filter(|c| {
                    ticked
                        .get(&c.book)
                        .is_some_and(|fields| fields.contains(&DetailField::Cover))
                        && rows
                            .get(&c.book.0)
                            .is_some_and(|row| row.is_missing(DetailField::Cover))
                })
                .map(|c| c.book)
                .collect();
            Ok((store.blobs().clone(), books))
        })?;
        let mut covers: HashMap<BookId, (ryn_store::BlobRef, CoverOrigin)> = HashMap::new();
        let mut covers_gone = Vec::new();
        for change in changes.iter().filter(|c| cover_books.contains(&c.book)) {
            let Some(image) = found_cover(change)? else {
                covers_gone.push(change.book);
                continue;
            };
            if let Some(Some(cover)) = crate::details::store_cover(&blobs, Some(&Some(image)))? {
                covers.insert(change.book, cover);
            }
        }
        self.with_store(&library, |store| {
            let rows = health_rows(store)?;
            let mut events = Vec::new();
            let mut applied = AppliedFound::default();
            for change in &changes {
                let Some(fields) = ticked.get(&change.book) else {
                    continue;
                };
                let Some(row) = rows.get(&change.book.0) else {
                    continue;
                };
                let is_gone = fields.contains(&DetailField::Cover)
                    && row.is_missing(DetailField::Cover)
                    && covers_gone.contains(&change.book);
                applied.covers_gone += u32::from(is_gone);
                applied.changed_since += fields.len() as u32 - u32::from(is_gone);
                let cover = covers.get(&change.book).cloned();
                let fields: Vec<DetailField> = fields
                    .iter()
                    .copied()
                    .filter(|f| row.is_missing(*f))
                    .filter(|f| *f != DetailField::Cover || cover.is_some())
                    .collect();
                let cover = cover.filter(|_| fields.contains(&DetailField::Cover));
                let edit = edit_of(change, &fields)?;
                if edit.is_empty() && cover.is_none() {
                    continue;
                }
                let current = self.detail(store, change.book)?;
                let (mut more, report) = crate::details::edit_events_with_cover(
                    store.blobs(),
                    change.book,
                    &current,
                    &edit,
                    cover.map(Some),
                )?;
                if more.is_empty() {
                    continue;
                }
                let saved = report.changed_fields.len() as u32;
                applied.saved += saved;
                applied.changed_since = applied.changed_since.saturating_sub(saved);
                more.push(Event::MetadataFetched {
                    book: change.book,
                    sources: edit.fetched_from.clone(),
                    at: store.now(),
                });
                events.extend(more);
            }
            if !events.is_empty() {
                append(store, events)?;
            }
            Ok(applied)
        })
    }
}

impl dyn DetailsHost + '_ {
    pub fn fetch_metadata(&self, library: &LibraryId, book: BookId) -> ApiResult<FetchReport> {
        let merged = self.fetch_merged(library, book)?;
        self.with_store(library, |store| {
            let current = self.detail(store, book)?;
            let mut events = Vec::new();
            let mut changed = Vec::new();
            let described = current.description.as_ref().is_some_and(|d| !d.is_empty());
            if !described && merged.description.is_some() {
                events.push(Event::DescriptionSet {
                    book,
                    description: merged.description.clone(),
                });
                changed.push("description".to_owned());
            }
            if current.page_count.is_none() && merged.page_count.is_some() {
                events.push(Event::PageCountSet {
                    book,
                    pages: merged.page_count,
                    estimated: false,
                });
                // Not UI text: the key of a changed field; ryn-view gives its words (book::actions::field_words).
                changed.push("page count".to_owned());
            }
            if current.genres.is_empty() && !merged.genres.is_empty() {
                events.push(Event::GenresSet {
                    book,
                    genres: merged.genres.clone(),
                });
                changed.push("genres".to_owned());
            }
            let now = better_covers::Current::of(store, current.row.cover_path.as_deref(), book)?;
            if let Some(cover) = merged.cover.as_ref().filter(|c| now.takes(c.height)) {
                let blob = store
                    .put_blob_bytes(&cover.bytes, &cover.extension)
                    .map_err(store_error)?;
                if current.row.cover_path.as_deref() != Some(store.blobs().path(&blob).as_path()) {
                    let source = merged.field_sources.get("cover").cloned();
                    events.push(Event::CoverSet {
                        book,
                        cover: Some(blob),
                        origin: source.map(ryn_api::CoverOrigin::Fetched),
                    });
                    changed.push("cover".to_owned());
                }
            }
            for (scheme, value) in &merged.identifiers {
                if !current.identifiers.contains_key(scheme) {
                    events.push(Event::IdentifierSet {
                        book,
                        scheme: scheme.clone(),
                        value: Some(value.clone()),
                    });
                    // Not UI text: the key of a changed field; ryn-view gives its words.
                    changed.push(format!("{scheme} identifier"));
                }
            }
            if !events.is_empty() {
                events.push(Event::MetadataFetched {
                    book,
                    sources: merged.sources_used.clone(),
                    at: store.now(),
                });
            }
            ryn_host::store::append(store, events)?;
            Ok(FetchReport {
                sources_used: merged.sources_used.clone(),
                changed_fields: changed,
            })
        })
    }

    pub fn lookup_metadata(
        &self,
        library: &LibraryId,
        book: BookId,
        query: Option<&ryn_api::FetchQuery>,
    ) -> ApiResult<MetadataLookup> {
        let (merged, _) = self.fetch_merged_from(library, book, None, query)?;
        let mut lookup = details::lookup(merged, |id| self.source_name(id));
        let current = self.current_cover(library, book)?;
        if lookup
            .cover
            .as_ref()
            .is_some_and(|c| !current.takes(c.height))
        {
            lookup.cover = None;
            lookup.field_sources.remove("cover");
        } else if let Some(cover) = &mut lookup.cover {
            cover.replaces = current.size;
        }
        Ok(lookup)
    }

    pub fn fetch_cover(
        &self,
        library: &LibraryId,
        book: BookId,
        only: Option<&str>,
        query: Option<&ryn_api::FetchQuery>,
    ) -> ApiResult<CoverImage> {
        // Give the cover also if it is not taller: the user decides.
        let (merged, failure) = self.fetch_merged_from(library, book, only, query)?;
        let mut image = details::lookup(merged, |id| self.source_name(id))
            .cover
            .ok_or_else(|| {
                failure.unwrap_or_else(|| match only {
                    None => ApiError::not_found(text!("core-no-source-cover")),
                    Some(id) => ApiError::not_found(text!(
                        "core-source-no-cover",
                        source = self.source_name(id)
                    )),
                })
            })?;
        image.replaces = self.current_cover(library, book)?.size;
        Ok(image)
    }

    pub(crate) fn current_cover(
        &self,
        library: &LibraryId,
        book: BookId,
    ) -> ApiResult<better_covers::Current> {
        self.with_store(library, |store| {
            let detail = self.detail(store, book)?;
            better_covers::Current::of(store, detail.row.cover_path.as_deref(), book)
        })
    }

    fn fetch_merged(&self, library: &LibraryId, book: BookId) -> ApiResult<ryn_metadata::Merged> {
        let (merged, _) = self.fetch_merged_from(library, book, None, None)?;
        Ok(merged)
    }

    fn fetch_merged_from(
        &self,
        library: &LibraryId,
        book: BookId,
        only: Option<&str>,
        typed: Option<&ryn_api::FetchQuery>,
    ) -> ApiResult<(ryn_metadata::Merged, Option<ApiError>)> {
        let before = self.book(library, book)?;
        let query = query_of(&before, typed);
        let sources: Vec<Arc<dyn ryn_metadata::MetadataSource>> = self
            .metadata_sources()
            .iter()
            .filter(|s| only.is_none_or(|id| s.id() == id))
            .cloned()
            .collect();
        if sources.is_empty() {
            return Err(ApiError::not_found(format!(
                // Not UI text: an error for developers: the app names only a source of the list.
                "There is no metadata source `{}`.",
                only.unwrap_or_default()
            )));
        }
        let (merged, errors) = ryn_metadata::fetch_each(&sources, self.http().as_ref(), &query)
            .map_err(|e| fetch_errors::metadata_error(&e))?;
        if merged.sources_used.is_empty() {
            return Err(fetch_errors::fetch_error(&sources, &merged, &errors));
        }
        let failure =
            (!errors.is_empty()).then(|| fetch_errors::fetch_error(&sources, &merged, &errors));
        Ok((merged, failure))
    }
}
