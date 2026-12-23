//! Clean up and the review of "Add books"; `ryn-match` finds the duplicates.
//!
//! `ryn-core` keeps the state of this crate in the field `known_health` of `Core`, and gives it
//! to this crate through [`HealthHost`] (`crates/ryn-core/src/hosts/health.rs`), with the calls
//! into the other areas: the add of book files, the searches for covers and details, the detail
//! of a book, and the comic cache.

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

/// The handles of this crate beyond [`Host`]: the state of Library health, which `Core` holds,
/// and the calls into the other areas. `ryn-core` implements it for `Core`.
pub trait HealthHost: Host {
    /// The last count of Library health of each library (`Core::known_health`).
    fn known_health(&self) -> &KnownHealth;
    /// The index of the cover thumbnails that exist (`Core::known_thumbs`).
    fn known_thumbs(&self) -> &KnownThumbs;
    /// Adds files in their modes (`Core::add_book_files`). The files that wait for the review
    /// come back beside the report.
    fn add_book_files(
        &self,
        library: &LibraryId,
        files: &[(PathBuf, AddMode)],
    ) -> ApiResult<(AddReport, Vec<(PathBuf, Review)>)>;
    /// Starts "Find better covers" on `books` (`ryn_details`, `begin_find_covers`).
    fn begin_find_covers(&self, library: &LibraryId, books: &[BookId]) -> ApiResult<Job>;
    /// Starts "Fetch missing details" on `books`, each with the fields to fetch
    /// (`ryn_details`, `begin_fetch_details`).
    fn begin_fetch_details(
        &self,
        library: &LibraryId,
        books: Vec<(BookId, Vec<DetailField>)>,
    ) -> ApiResult<Job>;
    /// The detail of a book, as the app shows it (`BookCalls::book`).
    fn book(&self, library: &LibraryId, book: BookId) -> ApiResult<BookDetail>;
    /// Drops the cache files of the comic archives with the content hashes `hashes`
    /// (`forget_comics` of `ryn-reading`).
    fn forget_comics(&self, library: &LibraryId, hashes: &[String]);
    /// Detects the automatic voice of a book again, for its language (`Core::ensure_voice`).
    fn detect_voice(&self, library: &LibraryId, book: BookId) -> ApiResult<()>;
}

impl dyn HealthHost + '_ {
    /// Runs `f` with the store of a library ([`ryn_host::with_store`]).
    fn with_store<T>(
        &self,
        library: &LibraryId,
        f: impl FnOnce(&mut Store) -> ApiResult<T>,
    ) -> ApiResult<T> {
        ryn_host::with_store(self, library, f)
    }
}

/// The number of files that the scan reads before it keeps their results.
const SCAN_BATCH: usize = 32;

/// What the panel shows of one library, counted once for each version of the library
/// and the fields that count.
pub(crate) struct Counted {
    version: u64,
    fields: Vec<DetailField>,
    rows: Vec<HealthRow>,
    groups: Vec<Group>,
    /// The findings that show, by check.
    findings: BTreeMap<Check, Vec<Found>>,
    ignored: BTreeMap<Check, u32>,
    /// The findings that the user ignored, by check, by title.
    ignored_found: BTreeMap<Check, Vec<Found>>,
    /// The Small cover findings that a search for a taller cover settled.
    settled: u32,
    unchecked: u32,
}

/// The last count of each library. The scan of the files changes the cache, not the
/// version of the library: it drops the count of its library.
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

/// The fields that count and that the book of `row` has no value in, in the order of
/// [`DetailField::ALL`].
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
    // The place of each book by its folded title: the findings sort by a number.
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
    // A search for a taller cover that found none settles the finding of that cover.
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

    /// The rows of `books` with their grid thumbnails, in the order of `books`.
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

    /// The books of every finding of `check` that shows, also those past
    /// [`MAX_FINDINGS`], by title, each with the fields that count and that it has no
    /// value in (empty for another check than Missing details).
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

    /// "Fetch missing details…" of the selection bar: "Fetch missing details" on `books`,
    /// each with the fields that count and that it has no value in. An ignored finding
    /// does not matter: the user chose the books. A book without such a field, and a book
    /// that the library does not have, are left out.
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

    /// Reads the files that the cache has no facts of, in batches, without the library
    /// lock while it reads.
    pub fn check_files_of(&self, library: &LibraryId) -> ApiResult<u32> {
        let (todo, blobs) = self.with_store(library, |store| {
            let todo = store
                .cache()
                .unchecked_files(print::PRINT_RULES, CHECK_RULES)
                .map_err(store_error)?;
            Ok((todo, store.blobs().clone()))
        })?;
        let total = todo.len() as u32;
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
                .collect();
            self.with_store(library, |store| files::keep(store, batch))?;
            self.known_health().forget(library);
        }
        Ok(total)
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

    /// The Undo of "Not duplicates": the record `not_duplicates_undone`. A set of books
    /// without a mark changes nothing.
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

    /// The books of each duplicate group that has `book`, from every group of the count and
    /// not only from the first [`MAX_GROUPS`] that the panel shows.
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
        // The places of the bookmarks in the file of the kept book, from the step before. The
        // next step asks again if the library changed since.
        let mut carried = None;
        let (hashes, new_language) = loop {
            let step = self.with_store(library, |store| {
                let events = match merge::events(self, store, merge, carried.as_ref())? {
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
                append(store, events)?;
                Ok(Ok((hashes, new_language)))
            })?;
            match step {
                Ok(done) => break done,
                Err(carry) => carried = Some(carry.find()?),
            }
        };
        // A comic whose archive did not move to the kept book drops its cache files.
        let kept = self.book(library, merge.keep)?;
        let keep_hashes = kept.comic_hashes();
        let gone: Vec<String> = hashes
            .into_iter()
            .filter(|h| !keep_hashes.contains(h))
            .collect();
        self.forget_comics(library, &gone);
        // The automatic voice follows the language, as after an edit of the details.
        if new_language {
            self.detect_voice(library, merge.keep)?;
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

    /// Adds files in their modes, and gives each file of the review the row of its book.
    pub fn add_in_modes(
        &self,
        library: &LibraryId,
        files: &[(PathBuf, AddMode)],
    ) -> ApiResult<AddReport> {
        // In the App Sandbox, a file of a command comes from a folder that the user allowed
        // for the command-line program: this process opens it before it reads the file.
        for (path, _) in files {
            self.open_access(path);
        }
        // The library lock is held only for the records of each file, and a file keeps no
        // identifier of a sync service.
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
                    // The book of the match was removed since: the file gets a new check.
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
#[path = "lib_review_of_a_removed_book_tests.rs"]
mod review_of_a_removed_book_tests;
