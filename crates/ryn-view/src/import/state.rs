use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::Duration;

use ryn_api::{
    AddReport, ApiResult, BookId, CalibreBook, CalibreScan, ConnectedMacs, Connection, FileCheck,
    ImportInto, Job, LibraryId, LibraryInfo, UnseenImports,
};

use super::drop::{self as drops, DropView};
use super::{add_message, not_reviewed_sentence};
use crate::asks::Asks;
use crate::library;
use crate::state::{Screen, ViewState};

#[derive(Debug, Clone, PartialEq)]
pub struct ImportForm {
    pub scan: Option<CalibreScan>,
    /// The folder of the scan that runs. The inner `None` is the default location.
    pub scanning: Option<Option<PathBuf>>,
    pub failed_source: Option<PathBuf>,
    pub error: Option<String>,
    pub into: Option<LibraryId>,
    /// The count of books is `None` if the library cannot be read now: it can have books.
    pub libraries: Vec<(LibraryInfo, Option<u32>)>,
    /// One entry for each book of `CalibreScan::list`, in its order: true if the library has it.
    /// `None` while the comparison runs, after it failed, and if the sheet compares nothing.
    pub matches: Option<Vec<bool>>,
    pub compare_error: Option<String>,
    /// The books whose tick the user changed. At first, a book that the library does not have is
    /// ticked, and a book that it has is not.
    pub toggled: HashSet<BookId>,
    pub compares_asked: Asks,
    pub libraries_known: bool,
    pub starting: bool,
    pub sandboxed: bool,
    pub default_source: PathBuf,
    /// True once the folder chooser of the system opened. When the window is active again, Orca
    /// says the texts of the dialog again, so the list of what comes over is then no text for a
    /// screen reader.
    pub left_for_chooser: bool,
    pub proposed_name: String,
}

impl Default for ImportForm {
    fn default() -> ImportForm {
        ImportForm {
            scan: None,
            scanning: None,
            failed_source: None,
            error: None,
            into: None,
            libraries: Vec::new(),
            matches: None,
            compare_error: None,
            toggled: HashSet::new(),
            compares_asked: Asks::default(),
            libraries_known: false,
            starting: false,
            sandboxed: false,
            default_source: PathBuf::new(),
            left_for_chooser: false,
            proposed_name: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportRequest {
    pub source: PathBuf,
    pub into: ImportInto,
    pub skip: Vec<BookId>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CompareRequest {
    pub library: LibraryId,
    pub books: Vec<CalibreBook>,
    pub asked: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportRow {
    pub id: BookId,
    pub title: String,
    pub authors: String,
    pub have: bool,
    pub ticked: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScanApplied {
    Stale,
    Found { library_name: String },
    Failed,
}

impl ImportForm {
    pub fn default_library_name() -> &'static str {
        ryn_text::text!("core-calibre-library-name")
    }

    pub fn propose_name(&mut self, name: &str, libraries: &[LibraryInfo]) -> String {
        self.proposed_name = free_library_name(name, libraries);
        self.proposed_name.clone()
    }

    pub fn name_after_scan(
        &mut self,
        field: &str,
        library_name: &str,
        libraries: &[LibraryInfo],
    ) -> Option<String> {
        if field != self.proposed_name {
            return None;
        }
        let name = self.propose_name(library_name, libraries);
        (field != name).then_some(name)
    }

    pub fn new(sandboxed: bool) -> ImportForm {
        ImportForm {
            sandboxed,
            ..ImportForm::default()
        }
    }

    pub fn scans_at_open(&self, source: Option<&Path>) -> bool {
        source.is_some() || !self.sandboxed
    }

    pub fn begin_scan(&mut self, source: Option<PathBuf>) {
        self.scanning = Some(source);
        self.failed_source = None;
        self.scan = None;
        self.matches = None;
        self.toggled.clear();
        self.compares_asked.end_all();
        self.compare_error = None;
        self.error = None;
    }

    pub fn apply_scan(
        &mut self,
        scan: ApiResult<CalibreScan>,
        asked: Option<&Path>,
    ) -> ScanApplied {
        if self.scanning.as_ref().map(|s| s.as_deref()) != Some(asked) {
            return ScanApplied::Stale;
        }
        self.scanning = None;
        self.toggled.clear();
        self.matches = None;
        match scan {
            Ok(scan) => {
                let library_name = ryn_api::import_library_name(&scan.source);
                self.scan = Some(scan);
                ScanApplied::Found { library_name }
            }
            Err(error) => {
                self.scan = None;
                self.failed_source = asked.map(Path::to_owned);
                self.error = Some(error.message);
                ScanApplied::Failed
            }
        }
    }

    pub fn apply_libraries(&mut self, libraries: Vec<(LibraryInfo, Option<u32>)>) {
        self.libraries = libraries;
        self.libraries_known = true;
        if let Some(into) = &self.into
            && !self.libraries.iter().any(|(l, _)| &l.id == into)
        {
            self.into = None;
        }
    }

    /// Without a library to choose, the row is no radio group: Orca would say "selected radio
    /// button, 1 of 1".
    pub fn offers_a_choice(&self) -> bool {
        !self.libraries.is_empty()
    }

    pub fn choose_library(&mut self, into: Option<LibraryId>) -> Option<CompareRequest> {
        self.into = into;
        self.toggled.clear();
        self.compare_request()
    }

    fn can_have_books(&self, library: &LibraryId) -> bool {
        self.libraries
            .iter()
            .any(|(l, books)| &l.id == library && *books != Some(0))
    }

    pub fn lists_books(&self) -> bool {
        self.into.as_ref().is_some_and(|l| self.can_have_books(l))
            && self.scan.as_ref().is_some_and(|s| !s.list.is_empty())
    }

    pub fn compare_request(&mut self) -> Option<CompareRequest> {
        let asked = self.compares_asked.ask();
        self.matches = None;
        self.compare_error = None;
        if !self.lists_books() {
            return None;
        }
        Some(CompareRequest {
            library: self.into.clone()?,
            books: self.scan.as_ref()?.list.clone(),
            asked,
        })
    }

    pub fn apply_compare(&mut self, asked: u64, reply: ApiResult<Vec<bool>>) -> bool {
        if !self.compares_asked.is_latest(asked) {
            return false;
        }
        let count = self.scan.as_ref().map_or(0, |s| s.list.len());
        match reply {
            Ok(matches) if matches.len() == count => self.matches = Some(matches),
            Ok(_) => self.matches = Some(vec![false; count]),
            Err(error) => self.compare_error = Some(error.message),
        }
        true
    }

    pub fn comparing(&self) -> bool {
        self.lists_books() && self.matches.is_none() && self.compare_error.is_none()
    }

    pub fn into_name(&self) -> Option<&str> {
        let into = self.into.as_ref()?;
        self.libraries
            .iter()
            .find(|(l, _)| &l.id == into)
            .map(|(l, _)| l.name.as_str())
    }

    fn compared_books(&self) -> Option<impl Iterator<Item = (&CalibreBook, bool)>> {
        if !self.lists_books() {
            return None;
        }
        let scan = self.scan.as_ref()?;
        let matches = self.matches.as_ref()?;
        Some(scan.list.iter().zip(matches.iter().copied()))
    }

    fn is_ticked(&self, book: &CalibreBook, have: bool) -> bool {
        have == self.toggled.contains(&book.id)
    }

    pub fn rows(&self) -> Vec<ImportRow> {
        let Some(books) = self.compared_books() else {
            return Vec::new();
        };
        let (have, new): (Vec<ImportRow>, Vec<ImportRow>) = books
            .map(|(book, have)| ImportRow {
                id: book.id,
                title: book.title.clone(),
                authors: crate::health::authors_text(&book.authors),
                have,
                ticked: self.is_ticked(book, have),
            })
            .partition(|row| row.have);
        new.into_iter().chain(have).collect()
    }

    pub fn toggle(&mut self, book: BookId) {
        if !self.toggled.remove(&book) {
            self.toggled.insert(book);
        }
    }

    /// The number of books that the import takes, and the estimate of their time in seconds.
    pub fn taken(&self) -> (u32, u64) {
        let Some(scan) = &self.scan else {
            return (0, 0);
        };
        if !self.lists_books() {
            return (scan.books, scan.seconds);
        }
        let Some(books) = self.compared_books() else {
            return (0, 0);
        };
        let (count, seconds) = books
            .filter(|(book, have)| self.is_ticked(book, *have))
            .fold((0u32, 0.0f64), |(count, seconds), (book, _)| {
                (count + 1, seconds + book.seconds)
            });
        let seconds = if count == 0 {
            0
        } else {
            (seconds.ceil() as u64).max(1)
        };
        (count, seconds)
    }

    pub fn have_count(&self) -> usize {
        self.compared_books()
            .map_or(0, |books| books.filter(|(_, have)| *have).count())
    }

    fn skip(&self) -> Vec<BookId> {
        self.compared_books().map_or_else(Vec::new, |books| {
            books
                .filter(|(book, have)| !self.is_ticked(book, *have))
                .map(|(book, _)| book.id)
                .collect()
        })
    }

    pub fn start_label(&self) -> String {
        match self.taken().0 {
            0 => ryn_text::text!("library-import").to_owned(),
            books => ryn_text::text!(
                "library-import-books",
                books = crate::format::books_text(books.into())
            ),
        }
    }

    pub fn folder(&self) -> Option<PathBuf> {
        self.scan
            .as_ref()
            .map(|s| s.source.clone())
            .or_else(|| self.scanning.clone().flatten())
            .or_else(|| self.failed_source.clone())
    }

    pub fn source_path(&self) -> PathBuf {
        self.folder().unwrap_or_else(|| self.default_source.clone())
    }

    pub fn waits_for_folder(&self) -> bool {
        self.sandboxed && self.folder().is_none() && self.scanning.is_none()
    }

    /// If the dialog took the focus while the scan ran, Orca would say "The time shows after you
    /// choose the library.", and no later status would say the time.
    pub fn takes_first_focus(&self) -> bool {
        self.waits_for_folder() || (self.libraries_known && self.scanning.is_none())
    }

    pub fn ready(&self) -> bool {
        self.scan.as_ref().is_some_and(|s| s.books > 0)
    }

    pub fn into_new_library(&self) -> bool {
        self.into.is_none()
    }

    pub fn start_request(&self, typed: &str) -> Option<ImportRequest> {
        let scan = self.scan.as_ref().filter(|s| s.books > 0)?;
        if self.starting || self.comparing() || self.taken().0 == 0 {
            return None;
        }
        let source = scan.source.clone();
        let into = match &self.into {
            Some(library) => ImportInto::Library(library.clone()),
            None => ImportInto::NewLibrary(new_library_name(typed, &source)),
        };
        Some(ImportRequest {
            source,
            into,
            skip: self.skip(),
        })
    }

    pub fn can_start(&self, typed: &str, libraries: &[LibraryInfo]) -> bool {
        let Some(request) = self.start_request(typed) else {
            return false;
        };
        match request.into {
            ImportInto::NewLibrary(name) => ryn_api::library_name_free(&name, libraries, None),
            ImportInto::Library(_) => true,
        }
    }
}

fn new_library_name(typed: &str, source: &Path) -> String {
    let typed = typed.trim();
    if typed.is_empty() {
        ryn_api::import_library_name(source)
    } else {
        typed.to_owned()
    }
}

pub fn free_library_name(name: &str, libraries: &[LibraryInfo]) -> String {
    if ryn_api::library_name_free(name, libraries, None) {
        return name.to_owned();
    }
    (2u32..)
        .map(|n| format!("{} {n}", name.trim()))
        .find(|candidate| ryn_api::library_name_free(candidate, libraries, None))
        .unwrap_or_else(|| name.to_owned())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JobsRequest {
    pub remote: bool,
    pub away: bool,
    pub requests: bool,
    pub unseen_imports: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct JobsFound {
    pub jobs: Option<Vec<Job>>,
    pub jobs_of: Option<Connection>,
    pub app_jobs: Option<Vec<Job>>,
    pub this_mac: Option<Vec<LibraryInfo>>,
    pub pending: Option<library::QueueFound>,
    pub macs: Option<ConnectedMacs>,
    pub unseen_imports: Option<UnseenImports>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct JobsApplied {
    pub toast: bool,
    pub reload_libraries: bool,
    pub refresh: bool,
    pub imports_seen: Vec<Job>,
    pub covers_finished: Vec<Job>,
    pub details_finished: Vec<Job>,
    pub changed: bool,
    pub running: bool,
}

pub const JOBS_FAST: Duration = Duration::from_millis(500);
pub const JOBS_SLOW: Duration = Duration::from_secs(2);
pub const REFRESH_TICKS: u32 = 4;

pub fn jobs_refresh_at(tick: u32) -> bool {
    tick.is_multiple_of(REFRESH_TICKS)
}

pub fn jobs_wait(running: bool) -> Duration {
    if running { JOBS_FAST } else { JOBS_SLOW }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AddApplied {
    pub clear_search: bool,
    pub then: AddThen,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddThen {
    Refresh,
    RevealDropped,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DropAdd {
    pub close_reader: bool,
    pub close_comic: bool,
    pub close_edit: bool,
    pub close_sync: bool,
    pub go: Screen,
    pub library: LibraryId,
    pub files: Vec<PathBuf>,
    pub skipped: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RevealDropped {
    FilterCleared,
    Reveal {
        books: Vec<BookId>,
        first: Option<BookId>,
    },
}

impl ViewState {
    pub fn adding_books(&self) -> bool {
        self.notices.runs(ryn_text::text!("import-adding-books"))
    }

    pub fn name_of_library(&self, library: &LibraryId) -> Option<String> {
        self.library
            .libraries
            .iter()
            .find(|l| &l.id == library)
            .map(|l| l.name.clone())
    }

    pub fn import_libraries_request(&self) -> Vec<LibraryInfo> {
        let mut libraries = self.library.libraries.clone();
        if let Some(current) = &self.library.current
            && let Some(i) = libraries.iter().position(|l| &l.id == current)
        {
            let first = libraries.remove(i);
            libraries.insert(0, first);
        }
        libraries
    }

    /// Returns the live status for a switch of the library. The focus goes to the search, whose
    /// name gives no library, so nothing else says the switch.
    pub fn apply_import_started(&mut self, job: Job) -> Option<&'static str> {
        let library = job.library.clone();
        self.library.extras.imports_done.remove(&library);
        self.list_import(job);
        let switched = self.library.current.as_ref() != Some(&library);
        self.go(Screen::Library);
        self.library.current = None;
        self.select_library(library);
        switched.then(|| ryn_text::text!("import-window-shows-library"))
    }

    pub fn import_done(&self) -> Option<&library::ImportDone> {
        let current = self.library.current.as_ref()?;
        self.library.extras.imports_done.get(current)
    }

    pub fn close_import_done(&mut self) -> Option<library::ImportDone> {
        let current = self.library.current.as_ref()?;
        self.library.extras.imports_done.remove(current)
    }

    pub fn list_import(&mut self, job: Job) {
        let jobs = &mut self.library.extras.jobs;
        jobs.retain(|j| j.id != job.id);
        jobs.push(job);
    }

    /// Each server counts its job IDs from 1.
    pub(crate) fn forget_jobs_of_server(&mut self) {
        let extras = &mut self.library.extras;
        extras.jobs.clear();
        extras.unseen_imports = None;
    }

    pub fn jobs_request(&self) -> JobsRequest {
        JobsRequest {
            remote: self.server.connection.shows_another_mac(),
            away: self.unreachable(),
            requests: self.server.has_waiting_requests(),
            unseen_imports: self.library.extras.unseen_imports.is_none(),
        }
    }

    pub fn apply_jobs_found(&mut self, found: JobsFound, refresh: bool) -> JobsApplied {
        let JobsFound {
            jobs,
            jobs_of,
            app_jobs,
            this_mac,
            pending,
            macs,
            unseen_imports,
        } = found;
        let mut applied = JobsApplied::default();
        if let Some(jobs) = app_jobs {
            applied.changed = !self.quit.asked.is_empty() && self.quit.jobs != jobs;
            self.quit.jobs = jobs;
        }
        if let Some(libraries) = this_mac {
            self.quit.libraries = libraries;
        }
        if let Some(unseen) = unseen_imports {
            self.library.extras.unseen_imports.get_or_insert(unseen);
        }
        let shown = &self.server.connection;
        let of_shown = !jobs_of.is_some_and(|server| server.is_other_server_than(shown));
        if let Some(jobs) = jobs.filter(|_| of_shown) {
            // The notice names the library, and the first jobs can come before the libraries.
            let libraries = &self.library.libraries;
            let named = |job: &Job| libraries.iter().any(|l| l.id == job.library);
            let extras = &mut self.library.extras;
            let current = self.library.current.clone();
            let done_before =
                library::running_import(&extras.jobs, current.as_ref()).map(|j| j.done);
            let mut finished: Vec<Job> = library::finished_jobs(&extras.jobs, &jobs)
                .into_iter()
                .filter(|j| j.kind == ryn_api::JobKind::Import)
                .cloned()
                .collect();
            if let Some(unseen) = &extras.unseen_imports {
                for job in library::unseen_ends(unseen, &jobs) {
                    if named(job) && !finished.iter().any(|j| j.id == job.id) {
                        finished.push(job.clone());
                    }
                }
            }
            applied.covers_finished = crate::covers::finished(&extras.jobs, &jobs)
                .into_iter()
                .cloned()
                .collect();
            applied.details_finished = crate::health::fetch::finished(&extras.jobs, &jobs)
                .into_iter()
                .cloned()
                .collect();
            applied.changed |= extras.jobs != jobs;
            extras.jobs = jobs;
            let done_now = library::running_import(&extras.jobs, current.as_ref()).map(|j| j.done);
            // Only an admin may read what a run found.
            if self.is_admin() {
                for job in &self.library.extras.jobs {
                    let library = job.library.clone();
                    if job.runs(ryn_api::JobKind::FindCovers) {
                        let run = self.find_covers.entry(library).or_default();
                        applied.changed |= run.take_over(job);
                    } else if job.runs(ryn_api::JobKind::FetchDetails) {
                        let run = self.fetch_details.entry(library).or_default();
                        applied.changed |= run.take_over(job);
                    }
                }
            }
            // The call of an import from an e-reader gives its end
            // (`ViewState::apply_device_import`): the job here only loads the books again.
            for job in finished
                .iter()
                .filter(|j| !j.device.as_ref().is_some_and(|d| d.here))
            {
                let name = self
                    .name_of_library(&job.library)
                    .unwrap_or_else(|| ryn_text::text!("import-the-library").to_owned());
                if job.state == ryn_api::JobState::Failed {
                    let (message, _) = library::job_message(job, &name);
                    self.notices.error(message);
                    applied.toast = true;
                } else {
                    let done = library::import_done(job, &name);
                    let imports_done = &mut self.library.extras.imports_done;
                    imports_done.insert(job.library.clone(), done);
                    applied.changed = true;
                }
                if let Some(unseen) = &mut self.library.extras.unseen_imports {
                    unseen.remove(&job.library);
                }
                applied.imports_seen.push(job.clone());
            }
            if !finished.is_empty() {
                applied.reload_libraries = true;
            } else if done_now != done_before && (refresh || done_before.is_none()) {
                applied.refresh = true;
            }
        }
        if let Some(pending) = pending {
            applied.changed |= self.library.extras.apply_queue(pending);
        }
        if let Some(macs) = macs
            && macs != self.server.macs
        {
            self.server.macs = macs;
            applied.changed = true;
        }
        let jobs = &self.library.extras.jobs;
        applied.running = library::running_import(jobs, None).is_some()
            || crate::covers::any_running(jobs)
            || crate::health::fetch::any_running(jobs);
        applied
    }

    /// If the window shows another library now, only the toast shows: the review and the selection
    /// hold book IDs of `library`.
    pub fn apply_add_report(
        &mut self,
        report: &AddReport,
        library: &LibraryId,
        skipped: usize,
        dropped: bool,
    ) -> AddApplied {
        let name = self.name_of_library(library);
        if self.library.current.as_ref() != Some(library) {
            let (message, failed) = add_message(report, name.as_deref(), skipped);
            let message = ryn_text::join_sentences(
                std::iter::once(message).chain(not_reviewed_sentence(report)),
            );
            if failed {
                self.notices.error(message);
            } else {
                self.notices.info(message);
            }
            return AddApplied {
                clear_search: false,
                then: AddThen::Refresh,
            };
        }
        self.health.open_add_review(report, library.clone(), false);
        let clear_search = match add_message(report, name.as_deref(), skipped) {
            (message, false) if !report.added.is_empty() => {
                self.library.extras.search_open = false;
                self.show_added(report.added.clone(), message);
                true
            }
            (_, false) if !report.review.is_empty() && skipped == 0 => false,
            (message, false) => {
                self.notices.info(message);
                false
            }
            (message, true) => {
                self.notices.error(message);
                false
            }
        };
        if !dropped
            && self.screen == Screen::Library
            && !self.holds_menu_book()
            && let Some(book) = report.added.first()
        {
            self.book.selected = Some(*book);
        }
        let then = if dropped && !report.dropped_books().is_empty() {
            AddThen::RevealDropped
        } else {
            AddThen::Refresh
        };
        AddApplied { clear_search, then }
    }

    pub fn apply_reveal_dropped(&mut self, report: &AddReport, may_clear: bool) -> RevealDropped {
        let books = report.dropped_books();
        let rows = self.visible_rows();
        let first = drops::first_dropped(&rows, report);
        let shown: HashSet<BookId> = rows.iter().flat_map(|r| r.book_ids()).collect();
        let hidden = books.iter().any(|b| !shown.contains(b));
        let narrowed = self.library.has_filters()
            || self.filter_count() > 0
            || self.library.query.filter.text.is_some();
        if may_clear && hidden && narrowed {
            self.library.query.filter = Default::default();
            self.sync.only_on_device = false;
            return RevealDropped::FilterCleared;
        }
        RevealDropped::Reveal { books, first }
    }

    pub fn drop_add(&self, checks: &[FileCheck], unsaved_edit: bool) -> Option<DropAdd> {
        if self.drop_view(checks, unsaved_edit).refused {
            return None;
        }
        let library = self.library.current.clone()?;
        let (files, skipped) = drops::addable_and_skipped(checks);
        Some(DropAdd {
            close_reader: true,
            close_comic: true,
            close_edit: true,
            close_sync: true,
            go: Screen::Library,
            library,
            files,
            skipped,
        })
    }

    pub fn drop_view(&self, checks: &[FileCheck], unsaved_edit: bool) -> DropView {
        if !self.server.connection.can_add_books() {
            return DropView {
                refused: true,
                title: ryn_text::text!("import-drop-cant-add-books").into(),
                note: Some(ryn_text::text!(
                    "import-drop-needs-admin",
                    name = self.server.connection.name.as_str()
                )),
                rows: Vec::new(),
                more: None,
            };
        }
        let library = self.library.current_library().map(|l| l.name.as_str());
        drops::drop_view(checks, library, unsaved_edit)
    }
}

#[cfg(test)]
#[path = "state_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "state_add_after_switch_tests.rs"]
mod add_after_switch_tests;

#[cfg(test)]
#[path = "state_import_without_a_window_tests.rs"]
mod import_without_a_window_tests;

#[cfg(test)]
#[path = "state_imports_of_two_libraries_tests.rs"]
mod imports_of_two_libraries_tests;

#[cfg(test)]
#[path = "state_into_library_tests.rs"]
mod into_library_tests;

#[cfg(test)]
#[path = "state_jobs_of_another_server_tests.rs"]
mod jobs_of_another_server_tests;

#[cfg(test)]
#[path = "state_take_over_run_tests.rs"]
mod take_over_run_tests;
