//! The view state of the import from calibre, the drop of files, and "Add books": the form
//! of the sheet, the requests and the replies of the actions, and what each reply changes.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::Duration;

use ryn_api::{
    AddReport, ApiResult, BookId, CalibreBook, CalibreScan, ConnectedMacs, FileCheck, ImportInto,
    Job, LibraryId, LibraryInfo, PendingChanges,
};

use super::add_message;
use super::drop::{self as drops, DropView};
use crate::asks::Asks;
use crate::library;
use crate::state::{Screen, ViewState};

/// The sheet "Import from calibre" (`Import.dc.html`, and `ImportIntoLibrary.dc.html` for a
/// library that has books), without its text input and its keyboard focus.
#[derive(Debug, Clone, PartialEq)]
pub struct ImportForm {
    pub scan: Option<CalibreScan>,
    /// The folder of the scan that runs. The inner `None` is the default location.
    pub scanning: Option<Option<PathBuf>>,
    pub error: Option<String>,
    /// The library of the import. `None` for a new library.
    pub into: Option<LibraryId>,
    /// The libraries of "Import into", the current library first, each with its number of
    /// books. "Import into" offers "A new library" with its name first, then these; a
    /// library without books says "Empty".
    pub libraries: Vec<(LibraryInfo, u32)>,
    /// For each book of [`CalibreScan::list`], true if the library `into` has it
    /// ([`ryn_api::calls::LibraryCalls::calibre_matches`]). `None` while the comparison
    /// runs, and when the sheet compares nothing ([`ImportForm::lists_books`]).
    pub matches: Option<Vec<bool>>,
    /// The books whose tick the user changed. A book that the library does not have is
    /// ticked at first; a book that it has is not.
    pub toggled: HashSet<BookId>,
    /// The comparisons: the answer of an earlier one is stale.
    pub compares_asked: Asks,
    /// True once the libraries of "Import into" came ([`ImportForm::apply_libraries`]): the
    /// sheet then knows whether "Import into" is a choice or one row without a choice.
    pub libraries_known: bool,
    /// In the App Sandbox the user picks the folder first.
    pub sandboxed: bool,
    /// The default location of a calibre library: the folder of a scan without a source.
    pub default_source: PathBuf,
    /// True once the folder chooser of the system opened over the sheet. When the window is
    /// active again, Orca presents the dialog again with its texts, and the reader would
    /// hear the whole list of what comes over a second time before the focused control.
    /// The list is then no text of the dialog for a screen reader: it was said when the sheet
    /// opened.
    pub left_for_chooser: bool,
    /// The last name that the sheet put into the field of the new library.
    pub proposed_name: String,
}

impl Default for ImportForm {
    fn default() -> ImportForm {
        ImportForm {
            scan: None,
            scanning: None,
            error: None,
            into: None,
            libraries: Vec::new(),
            matches: None,
            toggled: HashSet::new(),
            compares_asked: Asks::default(),
            libraries_known: false,
            sandboxed: false,
            default_source: PathBuf::new(),
            left_for_chooser: false,
            proposed_name: String::new(),
        }
    }
}

/// What [`super::actions::start_import`] sends.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportRequest {
    pub source: PathBuf,
    pub into: ImportInto,
    /// The calibre IDs of the books that the user left out.
    pub skip: Vec<BookId>,
}

/// What [`super::actions::compare_books`] sends: the books of the scan, for the library
/// that has books. `asked` is the count of [`ImportForm::compared`] at the request.
#[derive(Debug, Clone, PartialEq)]
pub struct CompareRequest {
    pub library: LibraryId,
    pub books: Vec<CalibreBook>,
    pub asked: u64,
}

/// A book of the list of the sheet (`ImportIntoLibrary.dc.html`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportRow {
    /// The calibre ID of the book.
    pub id: BookId,
    pub title: String,
    pub authors: String,
    /// True if the library has the book: the row is at the bottom, without the highlight.
    pub have: bool,
    /// True if the import takes the book.
    pub ticked: bool,
}

/// What [`ImportForm::apply_scan`] changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ScanApplied {
    /// The answer is for a folder that went: nothing changes.
    Stale,
    /// The scan worked. `library_name` goes into the field of the name.
    Found { library_name: String },
    /// The scan failed. The sheet shows the error.
    Failed,
}

impl ImportForm {
    /// The name of a new library of an import from calibre, in the language of the app
    /// ("Calibre Library", "Biblioteca do calibre"): the name that the import gives a library
    /// whose folder has no name (`core-calibre-library-name`). The field of the name starts
    /// with it, and a scan names the library after its folder (`ImportSandbox.dc.html`).
    /// After the import, the name is the data of the library: it does not change with the
    /// language.
    pub fn default_library_name() -> &'static str {
        ryn_text::text!("core-calibre-library-name")
    }

    /// The text of the name field for a new library with the name `name`, or with a free
    /// name after it ([`free_library_name`]).
    pub fn propose_name(&mut self, name: &str, libraries: &[LibraryInfo]) -> String {
        self.proposed_name = free_library_name(name, libraries);
        self.proposed_name.clone()
    }

    /// The new text of the name field after a scan that names the library `library_name`.
    /// `None` if the text `field` stays: also a text that the user typed.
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

    /// True if the sheet scans when it opens. In the App Sandbox without a source, the
    /// sheet waits for the user to pick the folder: the app reads no folder that the user
    /// did not select.
    pub fn scans_at_open(&self, source: Option<&Path>) -> bool {
        source.is_some() || !self.sandboxed
    }

    /// A scan of `source` starts. A later answer for another folder is stale.
    pub fn begin_scan(&mut self, source: Option<PathBuf>) {
        self.scanning = Some(source);
        self.error = None;
    }

    /// Takes the answer of the scan of `asked`. After a scan that worked, the front end
    /// sends [`ImportForm::compare_request`].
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
                self.error = Some(error.message);
                ScanApplied::Failed
            }
        }
    }

    /// Takes the libraries of "Import into" with their numbers of books. A chosen library
    /// that went goes back to a new library. The front end then sends
    /// [`ImportForm::compare_request`].
    pub fn apply_libraries(&mut self, libraries: Vec<(LibraryInfo, u32)>) {
        self.libraries = libraries;
        self.libraries_known = true;
        if let Some(into) = &self.into
            && !self.libraries.iter().any(|(l, _)| &l.id == into)
        {
            self.into = None;
        }
    }

    /// True if "Import into" offers a choice: a new library, or a library of the server.
    /// Without such a library, the only target is a new library, and the row is no radio
    /// group. Otherwise Orca says "A new library, selected radio button, 1 of 1", a choice
    /// that is not there.
    pub fn offers_a_choice(&self) -> bool {
        !self.libraries.is_empty()
    }

    /// The user chose the library of the import: `None` for a new library. The ticks of the
    /// user go. The front end sends the comparison that this returns.
    pub fn choose_library(&mut self, into: Option<LibraryId>) -> Option<CompareRequest> {
        self.into = into;
        self.toggled.clear();
        self.compare_request()
    }

    /// The number of books of the library `library`, if the sheet knows it.
    fn books_of(&self, library: &LibraryId) -> Option<u32> {
        self.libraries
            .iter()
            .find(|(l, _)| &l.id == library)
            .map(|(_, books)| *books)
    }

    /// True if the sheet lists the books of the scan (`ImportIntoLibrary.dc.html`): the
    /// import goes into a library that has books, and the scan found books. A new library
    /// and a library without books have none of them: every book comes in.
    pub fn lists_books(&self) -> bool {
        self.into
            .as_ref()
            .and_then(|l| self.books_of(l))
            .is_some_and(|books| books > 0)
            && self.scan.as_ref().is_some_and(|s| !s.list.is_empty())
    }

    /// The comparison of the books of the scan with the library of the import, if the sheet
    /// lists the books. Each call makes the answer of an earlier one stale.
    pub fn compare_request(&mut self) -> Option<CompareRequest> {
        let asked = self.compares_asked.ask();
        self.matches = None;
        if !self.lists_books() {
            return None;
        }
        Some(CompareRequest {
            library: self.into.clone()?,
            books: self.scan.as_ref()?.list.clone(),
            asked,
        })
    }

    /// Takes the answer of the comparison `asked`. Returns false if the answer is stale. A
    /// comparison that failed shows its error under the folder.
    pub fn apply_compare(&mut self, asked: u64, reply: ApiResult<Vec<bool>>) -> bool {
        if !self.compares_asked.is_latest(asked) {
            return false;
        }
        let count = self.scan.as_ref().map_or(0, |s| s.list.len());
        match reply {
            Ok(matches) if matches.len() == count => self.matches = Some(matches),
            // An answer for another list matches nothing.
            Ok(_) => self.matches = Some(vec![false; count]),
            Err(error) => self.error = Some(error.message),
        }
        true
    }

    /// True while the sheet waits for the comparison of the books.
    pub fn comparing(&self) -> bool {
        self.lists_books() && self.matches.is_none()
    }

    /// The name of the library of the import, if it is a library of the server.
    pub fn into_name(&self) -> Option<&str> {
        let into = self.into.as_ref()?;
        self.libraries
            .iter()
            .find(|(l, _)| &l.id == into)
            .map(|(l, _)| l.name.as_str())
    }

    /// Each book of the scan with true if the library has it, in the order of the scan.
    /// `None` until the comparison answers, and when the sheet lists no books.
    fn compared_books(&self) -> Option<impl Iterator<Item = (&CalibreBook, bool)>> {
        if !self.lists_books() {
            return None;
        }
        let scan = self.scan.as_ref()?;
        let matches = self.matches.as_ref()?;
        Some(scan.list.iter().zip(matches.iter().copied()))
    }

    /// True if the import takes `book`: a book that the library does not have, unless the
    /// user cleared it, or a book that it has, if the user ticked it.
    fn is_ticked(&self, book: &CalibreBook, have: bool) -> bool {
        have == self.toggled.contains(&book.id)
    }

    /// The books of the list: the books that the library does not have first, then the
    /// books that it has, each part in the order of the scan. Empty until the comparison
    /// answers, and when the sheet lists no books.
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

    /// The user ticks or clears the book `book` of the list.
    pub fn toggle(&mut self, book: BookId) {
        if !self.toggled.remove(&book) {
            self.toggled.insert(book);
        }
    }

    /// The number of books that the import takes, and the estimate of their time in
    /// seconds. A sheet that lists no books takes every book of the scan. While the
    /// comparison runs, the import takes no book yet.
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

    /// The number of books of the list that the library has.
    pub fn have_count(&self) -> usize {
        self.compared_books()
            .map_or(0, |books| books.filter(|(_, have)| *have).count())
    }

    /// The calibre IDs of the books that the import leaves out.
    fn skip(&self) -> Vec<BookId> {
        self.compared_books().map_or_else(Vec::new, |books| {
            books
                .filter(|(book, have)| !self.is_ticked(book, *have))
                .map(|(book, _)| book.id)
                .collect()
        })
    }

    /// The primary button: "Import 18 books", or "Import" while no book comes in.
    pub fn start_label(&self) -> String {
        match self.taken().0 {
            0 => ryn_text::text!("library-import").to_owned(),
            books => ryn_text::text!(
                "library-import-books",
                books = crate::format::books_text(books.into())
            ),
        }
    }

    /// The folder that the sheet shows: of the scan, else of the scan that runs.
    pub fn folder(&self) -> Option<PathBuf> {
        self.scan
            .as_ref()
            .map(|s| s.source.clone())
            .or_else(|| self.scanning.clone().flatten())
    }

    /// The folder that the field "calibre library" shows: [`ImportForm::folder`], else
    /// the default location.
    pub fn source_path(&self) -> PathBuf {
        self.folder().unwrap_or_else(|| self.default_source.clone())
    }

    /// True if the sheet waits for the user to pick the folder (`ImportSandbox.dc.html`).
    pub fn waits_for_folder(&self) -> bool {
        self.sandboxed && self.folder().is_none() && self.scanning.is_none()
    }

    /// True if the sheet can take its first focus: it waits for the folder, or the search
    /// for the libraries of "Import into" and the scan both answered. The search decides
    /// whether "Import into" is a choice. The scan gives the time of the import. If the
    /// dialog took the focus while the scan ran, Orca would say "The time shows after you
    /// choose the library." although the library is chosen, and no later status would say
    /// the time.
    pub fn takes_first_focus(&self) -> bool {
        self.waits_for_folder() || (self.libraries_known && self.scanning.is_none())
    }

    /// True if a scan found books: the import can start.
    pub fn ready(&self) -> bool {
        self.scan.as_ref().is_some_and(|s| s.books > 0)
    }

    pub fn into_new_library(&self) -> bool {
        self.into.is_none()
    }

    /// The request of the import. `typed` is the text of the field of the name. `None` if
    /// no scan found books, while the comparison runs, or if the user left out every book.
    pub fn start_request(&self, typed: &str) -> Option<ImportRequest> {
        let scan = self.scan.as_ref().filter(|s| s.books > 0)?;
        if self.comparing() || self.taken().0 == 0 {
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

    /// True if "Import" can start: a scan found books, the import takes a book and, for a
    /// new library, no library of `libraries` has its name, without regard to case.
    /// `typed` is the text of the field of the name.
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

/// The name of the new library: `typed`, else the name of the folder `source`.
fn new_library_name(typed: &str, source: &Path) -> String {
    let typed = typed.trim();
    if typed.is_empty() {
        ryn_api::import_library_name(source)
    } else {
        typed.to_owned()
    }
}

/// The name that the field of the sheet proposes for a new library: `name` if no library
/// of `libraries` has it, else "Calibre Library 2", "Calibre Library 3", and on.
pub fn free_library_name(name: &str, libraries: &[LibraryInfo]) -> String {
    if ryn_api::library_name_free(name, libraries, None) {
        return name.to_owned();
    }
    (2u32..)
        .map(|n| format!("{} {n}", name.trim()))
        .find(|candidate| ryn_api::library_name_free(candidate, libraries, None))
        .unwrap_or_else(|| name.to_owned())
}

/// What the watch of the jobs asks [`super::actions::poll_jobs`] for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JobsRequest {
    /// The app shows another Mac: the changes that wait for it count.
    pub remote: bool,
    /// The other Mac cannot be reached: nothing asks it for its jobs.
    pub away: bool,
    /// Requests to connect wait for the owner.
    pub requests: bool,
}

/// The reply of [`super::actions::poll_jobs`]. A call that failed gives `None`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct JobsFound {
    pub jobs: Option<Vec<Job>>,
    /// The jobs in the process of the app (`LibraryCalls::app_jobs`).
    pub app_jobs: Option<Vec<Job>>,
    /// The libraries of this Mac, for the names of the libraries of `app_jobs`.
    pub this_mac: Option<Vec<LibraryInfo>>,
    pub pending: Option<PendingChanges>,
    pub macs: Option<ConnectedMacs>,
}

/// The follow-up of [`ViewState::apply_jobs_found`], in this order.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct JobsApplied {
    /// A failed import set the error toast.
    pub toast: bool,
    /// An import finished: the libraries load again.
    pub reload_libraries: bool,
    /// Books arrived and no import finished: the library loads its books again.
    pub refresh: bool,
    /// The searches for covers that ended.
    pub covers_finished: Vec<Job>,
    /// The searches for details that ended.
    pub details_finished: Vec<Job>,
    /// Something that the window shows changed.
    pub changed: bool,
    /// An import, a search for covers, or a search for details runs: the watch asks often.
    pub running: bool,
}

/// While a job runs, the watch of the jobs asks for the jobs this often; else, every two
/// seconds.
pub const JOBS_FAST: Duration = Duration::from_millis(500);
pub const JOBS_SLOW: Duration = Duration::from_secs(2);
/// While books arrive, the library loads its books again at most every fourth check.
pub const REFRESH_TICKS: u32 = 4;

/// True if check `tick` of the watch of the jobs (the first is 0) may load the books of the
/// library again: the `refresh` of [`ViewState::apply_jobs_found`].
pub fn jobs_refresh_at(tick: u32) -> bool {
    tick.is_multiple_of(REFRESH_TICKS)
}

/// The wait of the watch of the jobs before its next check. `running` is
/// [`JobsApplied::running`] of the last check.
pub fn jobs_wait(running: bool) -> Duration {
    if running { JOBS_FAST } else { JOBS_SLOW }
}

/// The follow-up of [`ViewState::apply_add_report`], in the order of the fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AddApplied {
    /// The new books show: the field of the search goes empty.
    pub clear_search: bool,
    pub then: AddThen,
}

/// What the library does after an add, once the field of the search is set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddThen {
    /// The books load again.
    Refresh,
    /// A drop added or found books: the books load again, and then the front end runs
    /// [`ViewState::apply_reveal_dropped`].
    RevealDropped,
}

/// What a drop of files does ([`ViewState::drop_add`]), in the order of the fields. The
/// front end then runs `actions::add_files_then` for the drop.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DropAdd {
    pub close_reader: bool,
    pub close_comic: bool,
    pub close_edit: bool,
    pub close_sync: bool,
    pub go: Screen,
    pub library: LibraryId,
    /// The files that "Add books" reads.
    pub files: Vec<PathBuf>,
    /// The dropped files that "Add books" does not read.
    pub skipped: usize,
}

/// What [`ViewState::apply_reveal_dropped`] changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RevealDropped {
    /// A filter hid a dropped book, and the filter went: the books load again, then the
    /// front end asks again.
    FilterCleared,
    /// The library shows the dropped books. `first` is the book to scroll to.
    Reveal {
        books: Vec<BookId>,
        first: Option<BookId>,
    },
}

impl ViewState {
    /// True while an add of book files runs ("Add books" or a drop): the toast shows its
    /// busy line ([`Self::begin_call`] with `import-adding-books`).
    pub fn adding_books(&self) -> bool {
        self.notices.busy.as_deref() == Some(ryn_text::text!("import-adding-books"))
    }

    pub fn name_of_library(&self, library: &LibraryId) -> Option<String> {
        self.library
            .libraries
            .iter()
            .find(|l| &l.id == library)
            .map(|l| l.name.clone())
    }

    /// The libraries of "Import into": the current library first, then the order of the
    /// server.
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

    /// The import started: the library shows, and its job with it. The front end closes the
    /// sheet first, and loads the libraries after this. Returns what a live status says if
    /// the window now shows another library than before. Otherwise the switch is silent:
    /// the focus goes to the search, whose name gives no library, and the reader does not
    /// know which library shows.
    pub fn apply_import_started(&mut self, job: Job) -> Option<&'static str> {
        self.library.extras.import_done = None;
        self.library.extras.jobs.retain(|j| j.id != job.id);
        let library = job.library.clone();
        self.library.extras.jobs.push(job);
        let switched = self.library.current.as_ref() != Some(&library);
        self.go(Screen::Library);
        self.library.current = None;
        self.select_library(library);
        switched.then(|| ryn_text::text!("import-window-shows-library"))
    }

    pub fn jobs_request(&self) -> JobsRequest {
        let requests = self
            .server
            .status
            .as_ref()
            .is_some_and(|s| s.waiting_requests() > 0)
            || !self.server.macs.requests.is_empty()
            || !self.server.macs.access_requests.is_empty();
        JobsRequest {
            remote: self.server.connection.shows_another_mac(),
            away: self.unreachable(),
            requests,
        }
    }

    /// Takes what the watch of the jobs found. A finished import sets the notice of the
    /// library (`ImportDone.dc.html`), and a failed import its error toast; while
    /// books arrive, the library loads its books again. `refresh` is true at the checks
    /// where the library may load its books.
    pub fn apply_jobs_found(&mut self, found: JobsFound, refresh: bool) -> JobsApplied {
        let JobsFound {
            jobs,
            app_jobs,
            this_mac,
            pending,
            macs,
        } = found;
        let mut applied = JobsApplied::default();
        if let Some(jobs) = app_jobs {
            applied.changed = !self.quit.asked.is_empty() && self.quit.jobs != jobs;
            self.quit.jobs = jobs;
        }
        if let Some(libraries) = this_mac {
            self.quit.libraries = libraries;
        }
        if let Some(jobs) = jobs {
            let extras = &mut self.library.extras;
            let current = self.library.current.clone();
            let done_before =
                library::running_import(&extras.jobs, current.as_ref()).map(|j| j.done);
            let finished: Vec<Job> = library::finished_jobs(&extras.jobs, &jobs)
                .into_iter()
                .filter(|j| j.kind == ryn_api::JobKind::Import)
                .cloned()
                .collect();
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
                    // The notice of the library stays until the user closes it: the import
                    // can end while the user is away (`ImportDone.dc.html`).
                    self.library.extras.import_done = Some(library::import_done(job, &name));
                    applied.changed = true;
                }
            }
            if !finished.is_empty() {
                applied.reload_libraries = true;
            } else if done_now != done_before && (refresh || done_before.is_none()) {
                applied.refresh = true;
            }
        }
        if let Some(pending) = pending {
            let extras = &mut self.library.extras;
            let peak = library::pending_peak(extras.pending_peak, &pending);
            if pending != extras.pending || peak != extras.pending_peak {
                extras.pending = pending;
                extras.pending_peak = peak;
                applied.changed = true;
            }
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

    /// The toast and the state after "Add books" or a drop into `library`
    /// (`LibraryAdded.dc.html`). After "Add books" (not `dropped`), the first new book is
    /// selected. If the window shows another library now, only the toast shows: the review
    /// and the selection hold book IDs of `library`, which belong to no other library.
    pub fn apply_add_report(
        &mut self,
        report: &AddReport,
        library: &LibraryId,
        skipped: usize,
        dropped: bool,
    ) -> AddApplied {
        let name = self.name_of_library(library);
        if self.library.current.as_ref() != Some(library) {
            match add_message(report, name.as_deref(), skipped) {
                (message, false) => self.notices.info(message),
                (message, true) => self.notices.error(message),
            }
            return AddApplied {
                clear_search: false,
                then: AddThen::Refresh,
            };
        }
        // Files that look like books of the library wait for the review.
        self.health.open_add_review(report, library.clone(), false);
        let clear_search = match add_message(report, name.as_deref(), skipped) {
            (message, false) if !report.added.is_empty() => {
                self.library.extras.search_open = false;
                self.show_added(report.added.clone(), message);
                true
            }
            // Only the review: it says what came in.
            (_, false) if !report.review.is_empty() => false,
            (message, false) => {
                self.notices.info(message);
                false
            }
            (message, true) => {
                self.notices.error(message);
                false
            }
        };
        if !dropped && let Some(book) = report.added.first() {
            self.book.selected = Some(*book);
        }
        let then = if dropped && !report.dropped_books().is_empty() {
            AddThen::RevealDropped
        } else {
            AddThen::Refresh
        };
        AddApplied { clear_search, then }
    }

    /// After a drop, the library shows the dropped books. With `may_clear`, a search or a
    /// filter that hides a dropped book goes first. The sort stays.
    pub fn apply_reveal_dropped(&mut self, report: &AddReport, may_clear: bool) -> RevealDropped {
        let books = report.dropped_books();
        let shown: Vec<BookId> = self.visible_rows().iter().map(|r| r.id).collect();
        let hidden = books.iter().any(|b| !shown.contains(b));
        let narrowed = self.library.has_filters()
            || self.filter_count() > 0
            || self.library.query.filter.text.is_some();
        if may_clear && hidden && narrowed {
            self.library.query.filter = Default::default();
            self.sync.only_on_device = false;
            return RevealDropped::FilterCleared;
        }
        RevealDropped::Reveal {
            first: drops::first_dropped(&shown, report),
            books,
        }
    }

    /// What a drop of `checks` does. `None` if the drop does nothing: the overlay refuses
    /// it, or no library is open. `unsaved_edit` is true if the edit sheet has changes.
    /// A drop that adds books closes the reader, the comic, the edit sheet, and the sync
    /// review, and the window goes to the library.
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

    /// What the overlay says about `checks`. A Mac that cannot add books gets a refusal
    /// before the other rules. `unsaved_edit` is true if the edit sheet has changes.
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
#[path = "state_into_library_tests.rs"]
mod into_library_tests;
