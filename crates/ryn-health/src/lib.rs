//! Clean up and the review of "Add books"; `ryn-match` finds the duplicates.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

mod checks;
mod fix;
mod merge;

use ryn_match::names;
use ryn_match::{duplicates, files, print};

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;

use parking_lot::Mutex;
use ryn_api::health::{
    AddAction, AddChoice, AddMatch, BookMerge, Check, CheckCount, DetailField, DuplicateBook,
    DuplicateGroup, Finding, Findings, FixChange, FixPreview, FixRequest, LibraryHealth,
    MAX_FINDINGS, MAX_GROUPS, MergePlan,
};
use ryn_api::{AddReport, ApiError, ApiResult, BookDetail, BookId, BookRow, Job, LibraryId};
use ryn_covers::KnownThumbs;
use ryn_formats::epub_check::CHECK_RULES;
use ryn_host::add_files::{AddMode, Review};
use ryn_host::store::{append, store_error};
use ryn_host::{Host, config};
use ryn_store::{Event, HealthRow, Store};
use ryn_text::text;

use checks::{FileFacts, Found};
use duplicates::Group;

pub trait HealthHost: Host {
    fn known_health(&self) -> &KnownHealth;
    fn known_thumbs(&self) -> &KnownThumbs;
    fn add_book_files(
        &self,
        library: &LibraryId,
        files: &[(PathBuf, AddMode)],
    ) -> ApiResult<(AddReport, Vec<(PathBuf, Review)>)>;
    fn begin_find_covers(&self, library: &LibraryId, books: &[BookId]) -> ApiResult<Job>;
    fn begin_fetch_details(
        &self,
        library: &LibraryId,
        books: Vec<(BookId, Vec<DetailField>)>,
    ) -> ApiResult<Job>;
    fn book(&self, library: &LibraryId, book: BookId) -> ApiResult<BookDetail>;
    fn forget_comics(&self, library: &LibraryId, hashes: &[String]);
    fn detect_voice(&self, library: &LibraryId, book: BookId) -> ApiResult<()>;
}

impl dyn HealthHost + '_ {
    fn with_store<T>(
        &self,
        library: &LibraryId,
        f: impl FnOnce(&mut Store) -> ApiResult<T>,
    ) -> ApiResult<T> {
        ryn_host::with_store(self, library, f)
    }
}

const SCAN_BATCH: usize = 32;

pub(crate) struct Counted {
    version: u64,
    fields: Vec<DetailField>,
    rows: Vec<HealthRow>,
    groups: Vec<Group>,
    findings: BTreeMap<Check, Vec<Found>>,
    ignored: BTreeMap<Check, u32>,
    ignored_found: BTreeMap<Check, Vec<Found>>,
    settled: u32,
    unchecked: u32,
}

/// The scan of the files does not change the version of the library: it drops the count itself.
#[derive(Default)]
pub struct KnownHealth(Mutex<HashMap<LibraryId, Arc<Counted>>>);

impl KnownHealth {
    fn get(
        &self,
        library: &LibraryId,
        version: u64,
        fields: &[DetailField],
    ) -> Option<Arc<Counted>> {
        self.0
            .lock()
            .get(library)
            .filter(|c| c.version == version && c.fields == fields)
            .cloned()
    }

    fn set(&self, library: &LibraryId, counted: Arc<Counted>) {
        self.0.lock().insert(library.clone(), counted);
    }

    pub(crate) fn forget(&self, library: &LibraryId) {
        self.0.lock().remove(library);
    }
}

fn missing_fields(counted: &Counted, row: &HealthRow) -> Vec<DetailField> {
    DetailField::ALL
        .into_iter()
        .filter(|field| counted.fields.contains(field) && row.is_missing(*field))
        .collect()
}

fn count(store: &Store, fields: &[DetailField]) -> ApiResult<Counted> {
    let cache = store.cache();
    let rows = cache.health_rows().map_err(store_error)?;
    let not_duplicates = cache.not_duplicates().map_err(store_error)?;
    let ignored_set = cache.ignored_findings().map_err(store_error)?;
    let files = FileFacts {
        failures: cache.conversion_failures().map_err(store_error)?,
        partial: cache.partial_conversions().map_err(store_error)?,
        checks: cache.file_check_results(CHECK_RULES).map_err(store_error)?,
    };
    let unchecked = cache
        .unchecked_count(print::PRINT_RULES, CHECK_RULES)
        .map_err(store_error)?;
    let groups = duplicates::groups(&rows, &not_duplicates);
    let mut pairs: HashSet<(u64, u64)> = HashSet::new();
    for group in &groups {
        for (i, a) in group.books.iter().enumerate() {
            for b in &group.books[i + 1..] {
                pairs.insert((a.0.min(b.0), a.0.max(b.0)));
            }
        }
    }
    let mut findings = checks::run(&rows, fields, &files, &pairs);
    let mut by_title: Vec<(String, u64)> = rows
        .iter()
        .map(|r| (names::fold(&r.title), r.id.0))
        .collect();
    by_title.sort_unstable();
    let place: HashMap<u64, usize> = by_title
        .iter()
        .enumerate()
        .map(|(i, (_, id))| (*id, i))
        .collect();
    let settled_books: HashSet<u64> = rows
        .iter()
        .filter(|r| r.cover_settled)
        .map(|r| r.id.0)
        .collect();
    let small = findings.entry(Check::SmallCover).or_default();
    let before = small.len();
    small.retain(|f| !settled_books.contains(&f.book.0));
    let settled = (before - small.len()) as u32;
    let mut ignored = BTreeMap::new();
    let mut ignored_found = BTreeMap::new();
    for (check, found) in &mut findings {
        let (mut hidden, shown): (Vec<Found>, Vec<Found>) = std::mem::take(found)
            .into_iter()
            .partition(|f| ignored_set.contains(&(f.book.0, check.id().to_owned())));
        *found = shown;
        ignored.insert(*check, hidden.len() as u32);
        found.sort_by_cached_key(|f| (place.get(&f.book.0).copied(), f.book.0));
        hidden.sort_by_cached_key(|f| (place.get(&f.book.0).copied(), f.book.0));
        ignored_found.insert(*check, hidden);
    }
    Ok(Counted {
        version: store.version(),
        fields: fields.to_vec(),
        rows,
        groups,
        findings,
        ignored,
        ignored_found,
        settled,
        unchecked,
    })
}

impl dyn HealthHost + '_ {
    fn health_fields(&self) -> Vec<DetailField> {
        config::Settings::load(self.paths())
            .health_fields
            .unwrap_or_else(|| DetailField::DEFAULT.to_vec())
    }

    fn counted(&self, library: &LibraryId) -> ApiResult<Arc<Counted>> {
        let fields = self.health_fields();
        self.with_store(library, |store| {
            if let Some(known) = self.known_health().get(library, store.version(), &fields) {
                return Ok(known);
            }
            let counted = Arc::new(count(store, &fields)?);
            self.known_health().set(library, counted.clone());
            Ok(counted)
        })
    }

    fn health_book_rows(&self, library: &LibraryId, books: &[BookId]) -> ApiResult<Vec<BookRow>> {
        let mut rows = self.with_store(library, |store| {
            store
                .cache()
                .book_rows(books, store.blobs())
                .map_err(store_error)
        })?;
        ryn_covers::add_thumbnails(
            &self.paths().cover_thumbs(library, ryn_covers::GRID),
            &mut rows,
            self.known_thumbs(),
        );
        Ok(rows)
    }

    pub fn library_health_of(&self, library: &LibraryId) -> ApiResult<LibraryHealth> {
        let counted = self.counted(library)?;
        let shown: Vec<&Group> = counted.groups.iter().take(MAX_GROUPS).collect();
        let ids: Vec<BookId> = shown.iter().flat_map(|g| g.books.iter().copied()).collect();
        let rows: HashMap<u64, BookRow> = self
            .health_book_rows(library, &ids)?
            .into_iter()
            .map(|r| (r.id.0, r))
            .collect();
        let sizes: HashMap<u64, u64> = counted.rows.iter().map(|r| (r.id.0, r.size)).collect();
        let duplicates = shown
            .iter()
            .map(|g| DuplicateGroup {
                strength: g.strength,
                reason: g.reason.clone(),
                books: g
                    .books
                    .iter()
                    .filter_map(|b| {
                        Some(DuplicateBook {
                            row: rows.get(&b.0)?.clone(),
                            size: sizes.get(&b.0).copied().unwrap_or(0),
                        })
                    })
                    .collect(),
            })
            .filter(|g: &DuplicateGroup| g.books.len() > 1)
            .collect();
        Ok(LibraryHealth {
            duplicates,
            duplicate_count: counted.groups.len() as u32,
            checks: Check::ALL
                .iter()
                .map(|check| CheckCount {
                    check: *check,
                    count: counted.findings.get(check).map_or(0, |f| f.len() as u32),
                    ignored: counted.ignored.get(check).copied().unwrap_or(0),
                })
                .collect(),
            fields: counted.fields.clone(),
            unchecked: counted.unchecked,
        })
    }

    pub fn health_findings_of(&self, library: &LibraryId, check: Check) -> ApiResult<Findings> {
        let counted = self.counted(library)?;
        let found = counted
            .findings
            .get(&check)
            .map(Vec::as_slice)
            .unwrap_or_default();
        let shown = &found[..found.len().min(MAX_FINDINGS)];
        let hidden = counted
            .ignored_found
            .get(&check)
            .map(Vec::as_slice)
            .unwrap_or_default();
        let hidden = &hidden[..hidden.len().min(MAX_FINDINGS)];
        let ids: Vec<BookId> = shown.iter().chain(hidden).map(|f| f.book).collect();
        let rows: HashMap<u64, BookRow> = self
            .health_book_rows(library, &ids)?
            .into_iter()
            .map(|r| (r.id.0, r))
            .collect();
        let with_rows = |list: &[Found]| -> Vec<Finding> {
            list.iter()
                .filter_map(|f| {
                    Some(Finding {
                        row: rows.get(&f.book.0)?.clone(),
                        detail: f.detail.clone(),
                    })
                })
                .collect()
        };
        Ok(Findings {
            check,
            findings: with_rows(shown),
            total: found.len() as u32,
            ignored: counted.ignored.get(&check).copied().unwrap_or(0),
            settled: match check {
                Check::SmallCover => counted.settled,
                _ => 0,
            },
            ignored_findings: with_rows(hidden),
        })
    }

    pub(crate) fn finding_books(
        &self,
        library: &LibraryId,
        check: Check,
    ) -> ApiResult<Vec<(BookId, Vec<DetailField>)>> {
        let counted = self.counted(library)?;
        let rows: HashMap<u64, &HealthRow> = counted.rows.iter().map(|r| (r.id.0, r)).collect();
        let found = counted
            .findings
            .get(&check)
            .map(Vec::as_slice)
            .unwrap_or_default();
        Ok(found
            .iter()
            .map(|f| {
                let missing = match (check, rows.get(&f.book.0)) {
                    (Check::MissingDetails, Some(row)) => missing_fields(&counted, row),
                    _ => Vec::new(),
                };
                (f.book, missing)
            })
            .collect())
    }

    pub fn start_fetch_details_of(&self, library: &LibraryId, books: &[BookId]) -> ApiResult<Job> {
        let counted = self.counted(library)?;
        let rows: HashMap<u64, &HealthRow> = counted.rows.iter().map(|r| (r.id.0, r)).collect();
        let mut seen = HashSet::new();
        let missing: Vec<(BookId, Vec<DetailField>)> = books
            .iter()
            .filter(|book| seen.insert(book.0))
            .filter_map(|book| {
                let fields = missing_fields(&counted, rows.get(&book.0)?);
                (!fields.is_empty()).then_some((*book, fields))
            })
            .collect();
        if missing.is_empty() {
            return Err(ApiError::invalid(text!("core-selection-nothing-missing")));
        }
        self.begin_fetch_details(library, missing)
    }

    pub fn start_health_fetch_of(&self, library: &LibraryId, check: Check) -> ApiResult<Job> {
        if !matches!(check, Check::SmallCover | Check::MissingDetails) {
            return Err(ApiError::invalid(format!(
                // Not UI text: an error for developers: the app offers the bulk fetch only for these checks.
                "{} has no bulk fetch.",
                check.label()
            )));
        }
        let books = self.finding_books(library, check)?;
        if books.is_empty() {
            return Err(ApiError::invalid(format!(
                // Not UI text: the same error.
                "{} has no findings to fetch for.",
                check.label()
            )));
        }
        match check {
            Check::SmallCover => {
                let books: Vec<BookId> = books.into_iter().map(|(b, _)| b).collect();
                self.begin_find_covers(library, &books)
            }
            _ => self.begin_fetch_details(library, books),
        }
    }

    pub fn check_files_of(&self, library: &LibraryId) -> ApiResult<u32> {
        let (todo, blobs) = self.with_store(library, |store| {
            let todo = store
                .cache()
                .unchecked_files(print::PRINT_RULES, CHECK_RULES)
                .map_err(store_error)?;
            Ok((todo, store.blobs().clone()))
        })?;
        let mut kept = 0;
        let mut todo = todo.into_iter().peekable();
        while todo.peek().is_some() {
            let batch: Vec<files::Read> = todo
                .by_ref()
                .take(SCAN_BATCH)
                .map(|file| {
                    let blob = match &file {
                        ryn_store::UncheckedFile::Text { blob, .. }
                        | ryn_store::UncheckedFile::Epub { blob }
                        | ryn_store::UncheckedFile::Cover { blob } => blob.clone(),
                    };
                    files::read(file, &blobs.path(&blob))
                })
                .filter(|read| !matches!(read, files::Read::Unread))
                .collect();
            if batch.is_empty() {
                continue;
            }
            kept += batch.len() as u32;
            self.with_store(library, |store| files::keep(store, batch))?;
            self.known_health().forget(library);
        }
        Ok(kept)
    }

    pub fn set_not_duplicates_of(&self, library: &LibraryId, books: &[BookId]) -> ApiResult<()> {
        if books.len() < 2 {
            // Not UI text: an error for developers: the app offers the action only with the books it needs.
            return Err(ApiError::invalid("“Not duplicates” needs two books"));
        }
        self.with_store(library, |store| {
            for book in books {
                if !store.cache().book_exists(*book).map_err(store_error)? {
                    // Not UI text: an error for developers: the app names only a book of the check.
                    return Err(ApiError::not_found(format!("no book {book}")));
                }
            }
            append(
                store,
                vec![Event::NotDuplicates {
                    books: books.to_vec(),
                }],
            )
        })
    }

    pub fn undo_not_duplicates_of(&self, library: &LibraryId, books: &[BookId]) -> ApiResult<()> {
        let mut set = books.to_vec();
        set.sort_unstable();
        set.dedup();
        if set.len() < 2 {
            // Not UI text: an error for developers: the Undo names the books of a mark.
            return Err(ApiError::invalid(
                "the Undo of “Not duplicates” needs two books",
            ));
        }
        self.with_store(library, |store| {
            append(store, vec![Event::NotDuplicatesUndone { books: set }])
        })
    }

    pub fn duplicate_groups_of(
        &self,
        library: &LibraryId,
        book: BookId,
    ) -> ApiResult<Vec<Vec<BookId>>> {
        let counted = self.counted(library)?;
        let groups = counted.groups.iter().map(|g| &g.books);
        Ok(groups.filter(|g| g.contains(&book)).cloned().collect())
    }

    pub fn merge_plan_of(
        &self,
        library: &LibraryId,
        keep: BookId,
        others: &[BookId],
    ) -> ApiResult<MergePlan> {
        self.with_store(library, |store| merge::plan(self, store, keep, others))
    }

    pub fn merge_books_of(&self, library: &LibraryId, merge: &BookMerge) -> ApiResult<()> {
        let mut carried = None;
        let (hashes, new_language) = loop {
            let step = self.with_store(library, |store| {
                let mut events = match merge::events(self, store, merge, carried.as_ref())? {
                    merge::Step::Append(events) => events,
                    merge::Step::Find(carry) => return Ok(Err(carry)),
                };
                let mut hashes = Vec::new();
                for other in &merge.others {
                    hashes.extend(self.detail(store, *other)?.comic_hashes());
                }
                let new_language = events
                    .iter()
                    .any(|e| matches!(e, Event::LanguagesSet { .. }));
                if new_language {
                    let kept = self.detail(store, merge.keep)?;
                    events.push(ryn_host::voice::detect_later(&kept));
                }
                append(store, events)?;
                Ok(Ok((hashes, new_language)))
            })?;
            match step {
                Ok(done) => break done,
                Err(carry) => carried = Some(carry.find()?),
            }
        };
        // The books are combined: from here on, an error would say that they are not.
        let forgotten = self.book(library, merge.keep).map(|kept| {
            let keep_hashes = kept.comic_hashes();
            let gone: Vec<String> = hashes
                .into_iter()
                .filter(|h| !keep_hashes.contains(h))
                .collect();
            self.forget_comics(library, &gone);
        });
        let detected = if new_language {
            self.detect_voice(library, merge.keep)
        } else {
            Ok(())
        };
        for error in [forgotten, detected].into_iter().filter_map(Result::err) {
            log::warn!("after the merge into book {}: {error}", merge.keep);
        }
        Ok(())
    }

    pub fn ignore_finding_of(
        &self,
        library: &LibraryId,
        book: BookId,
        check: Check,
        ignored: bool,
    ) -> ApiResult<()> {
        self.with_store(library, |store| {
            if !store.cache().book_exists(book).map_err(store_error)? {
                // Not UI text: an error for developers: the app names only a book of the check.
                return Err(ApiError::not_found(format!("no book {book}")));
            }
            append(
                store,
                vec![Event::FindingIgnored {
                    book,
                    check: check.id().to_owned(),
                    ignored,
                }],
            )
        })
    }

    pub fn preview_fix_of(
        &self,
        library: &LibraryId,
        request: &FixRequest,
    ) -> ApiResult<FixPreview> {
        let counted = self.counted(library)?;
        let shown = |check: Check, book: BookId| {
            counted
                .findings
                .get(&check)
                .is_some_and(|f| f.iter().any(|f| f.book == book))
        };
        fix::preview(&counted.rows, request, &shown)
    }

    pub fn apply_fix_of(&self, library: &LibraryId, changes: &[FixChange]) -> ApiResult<()> {
        if changes.is_empty() {
            return Ok(());
        }
        self.with_store(library, |store| {
            let rows = store.cache().health_rows().map_err(store_error)?;
            let events = fix::events(&rows, changes)?;
            append(store, events)
        })
    }

    pub fn set_health_fields_to(&self, fields: &[DetailField]) -> ApiResult<()> {
        let mut fields = fields.to_vec();
        fields.sort();
        fields.dedup();
        config::Settings::update(self.paths(), |settings| {
            settings.health_fields = Some(fields);
            Ok(())
        })
    }

    pub fn add_in_modes(
        &self,
        library: &LibraryId,
        files: &[(PathBuf, AddMode)],
    ) -> ApiResult<AddReport> {
        // In the App Sandbox, this process must open a file of a command before it reads the file.
        for (path, _) in files {
            self.open_access(path);
        }
        let (mut report, reviews) = self.add_book_files(library, files)?;
        if !reviews.is_empty() {
            let ids: Vec<BookId> = reviews.iter().map(|(_, r)| r.book).collect();
            let rows: HashMap<u64, BookRow> = self
                .health_book_rows(library, &ids)?
                .into_iter()
                .map(|r| (r.id.0, r))
                .collect();
            let mut again = Vec::new();
            for (path, review) in reviews {
                let Some(book) = rows.get(&review.book.0).cloned() else {
                    again.push((path, AddMode::Check));
                    continue;
                };
                report.review.push(AddMatch {
                    can_add_to: !book.formats.contains(&review.format),
                    path,
                    title: review.title,
                    authors: review.authors,
                    format: review.format,
                    book,
                    strength: review.strength,
                });
            }
            if !again.is_empty() {
                match self.add_in_modes(library, &again) {
                    Ok(later) => report.append(later),
                    Err(error) => {
                        let failed = again.into_iter().map(|(path, _)| path);
                        report
                            .failed
                            .extend(failed.map(|path| (path, error.message.clone())));
                    }
                }
            }
        }
        Ok(report)
    }

    pub fn add_reviewed_files(
        &self,
        library: &LibraryId,
        choices: &[AddChoice],
    ) -> ApiResult<AddReport> {
        let files: Vec<(PathBuf, AddMode)> = choices
            .iter()
            .filter_map(|c| match c.action {
                AddAction::NewBook => Some((c.path.clone(), AddMode::New)),
                AddAction::AddTo { book } => Some((c.path.clone(), AddMode::Into(book))),
                AddAction::Skip => None,
            })
            .collect();
        self.add_in_modes(library, &files)
    }
}

#[cfg(test)]
#[path = "lib_merge_with_a_failed_end_tests.rs"]
mod merge_with_a_failed_end_tests;

#[cfg(test)]
mod test_rows;

#[cfg(test)]
#[path = "lib_review_of_a_removed_book_tests.rs"]
mod review_of_a_removed_book_tests;
