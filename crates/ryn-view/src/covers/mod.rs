//! "Find better covers" on a selection of books, and the sizes of a fetched cover: the
//! texts and the state that the window draws (`CoversFindBetterRunning.dc.html`,
//! `CoversFindBetterDone.dc.html`, `CoversFindBetter.dc.html`, `CoversFetch.dc.html`,
//! `CoversFetchSmaller.dc.html`).

pub mod actions;

use std::collections::HashSet;

use ryn_api::{
    ApiResult, BookId, CoverChange, CoverKept, CoverSize, FoundCovers, Job, JobId, JobKind,
    JobState, LibraryId,
};

use crate::health::ReviewSaved;
use crate::many::SelectionTarget;
use crate::state::{Notices, ViewState, grouped};
use ryn_text::text;

/// The label of the button that starts a run.
pub fn button() -> &'static str {
    text!("covers-button")
}

impl ViewState {
    /// The request of "Find better covers…" of the selection bar (`CoversSelection.dc.html`):
    /// the selected books and their library. `None` while a run of "Find better covers" or
    /// of "Fetch missing details" goes on in any library (`health::fetch::bulk_blocked`):
    /// the window keeps one run of each fetch, and a second run would take the notice and
    /// the review of the first. The button is then off, and its tooltip is
    /// `ViewState::bulk_blocked_tip`, as on the buttons of Library health.
    pub fn find_covers_target(&self) -> Option<SelectionTarget> {
        if crate::health::fetch::bulk_blocked(&self.library.extras.jobs) {
            return None;
        }
        self.selection_target()
    }
}

/// The request of "Replace": the finished run and the ticked books.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApplyCoversRequest {
    pub job: JobId,
    pub books: Vec<BookId>,
}

/// What the front end does after one finished job.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoversJobEnd {
    /// The job is not the job of the run: nothing changes.
    Other,
    /// The run failed, and the toast holds the error. The front end shows the toast, and
    /// then loads what the job found before the fault
    /// ([`FindCovers::apply_found_of_failed`]).
    Failed(JobId),
    /// The run ended: the front end loads what the job found.
    Ended(JobId),
}

/// What the front end does after [`FindCovers::apply_found`] or
/// [`FindCovers::apply_found_of_failed`], in the order of the fields.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CoversFound {
    /// The run settled the Small cover findings that no source beats.
    pub load_health: bool,
    pub toast: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct FindCovers {
    pub job: Option<JobId>,
    pub library: Option<LibraryId>,
    pub found: Option<FoundCovers>,
    pub reviewing: bool,
    pub unticked: HashSet<BookId>,
}

impl FindCovers {
    pub fn started(job: &Job) -> FindCovers {
        FindCovers {
            job: Some(job.id),
            library: Some(job.library.clone()),
            ..FindCovers::default()
        }
    }

    pub fn running<'a>(&self, jobs: &'a [Job]) -> Option<&'a Job> {
        let id = self.job?;
        jobs.iter()
            .find(|j| j.id == id && j.runs(JobKind::FindCovers))
    }

    /// The running job of this run, if it belongs to the library `current`: the notice
    /// of the library shows it.
    pub fn running_in<'a>(&self, jobs: &'a [Job], current: Option<&LibraryId>) -> Option<&'a Job> {
        self.running(jobs)
            .filter(|job| Some(&job.library) == current)
    }

    pub fn shows_found(&self, library: Option<&LibraryId>) -> bool {
        self.library.as_ref() == library
            && self.found.as_ref().is_some_and(|f| !f.changes.is_empty())
    }

    pub fn ticked(&self) -> Vec<BookId> {
        self.found
            .iter()
            .flat_map(|f| &f.changes)
            .map(|c| c.book)
            .filter(|b| !self.unticked.contains(b))
            .collect()
    }

    pub fn toggle(&mut self, book: BookId) {
        if !self.unticked.remove(&book) {
            self.unticked.insert(book);
        }
    }

    pub fn is_ticked(&self, book: BookId) -> bool {
        !self.unticked.contains(&book)
    }

    /// The run of `job` started: the run replaces the run before it, and `job` replaces its
    /// old entry at the end of `jobs`.
    pub fn apply_started(&mut self, job: Job, jobs: &mut Vec<Job>) {
        *self = FindCovers::started(&job);
        jobs.retain(|j| j.id != job.id);
        jobs.push(job);
    }

    /// Applies the end of `job`. The error of a run that failed goes to `notices`. The run
    /// stays: it keeps what it found before the fault, for the review.
    pub fn apply_finished_job(&mut self, job: Job, notices: &mut Notices) -> CoversJobEnd {
        if self.job != Some(job.id) {
            return CoversJobEnd::Other;
        }
        if job.state == JobState::Failed {
            notices.error(
                job.message
                    .unwrap_or_else(|| text!("covers-search-error").into()),
            );
            return CoversJobEnd::Failed(job.id);
        }
        CoversJobEnd::Ended(job.id)
    }

    /// True while the run of `job` is the current run. The reply of an older run is stale.
    pub fn waits_for(&self, job: JobId) -> bool {
        self.job == Some(job)
    }

    /// Takes the reply of [`actions::covers_jobs_finished`] for the run `job`. A reply of
    /// an older run changes nothing. If the run found no better cover, the run is over, and
    /// the follow-up holds the text of the toast.
    pub fn apply_found(&mut self, job: JobId, found: FoundCovers) -> CoversFound {
        if !self.waits_for(job) {
            return CoversFound::default();
        }
        if found.changes.is_empty() {
            *self = FindCovers::default();
            return CoversFound {
                load_health: true,
                toast: Some(none_message(&found)),
            };
        }
        self.found = Some(found);
        CoversFound {
            load_health: true,
            toast: None,
        }
    }

    /// [`Self::apply_found`] for a run that failed: its error shows already, and stays the
    /// only message. If the run found no better cover before the fault, or if `reply` is an
    /// error, for example of a server that started again and has no such run, the run is
    /// over. A failed run settles findings too, so Library health loads again.
    pub fn apply_found_of_failed(
        &mut self,
        job: JobId,
        reply: ApiResult<FoundCovers>,
    ) -> CoversFound {
        if !self.waits_for(job) {
            return CoversFound::default();
        }
        match reply {
            Ok(found) if !found.changes.is_empty() => self.found = Some(found),
            _ => *self = FindCovers::default(),
        }
        CoversFound {
            load_health: true,
            toast: None,
        }
    }

    /// The request of "Replace". Without a run or a ticked book, the action does nothing.
    pub fn apply_covers_request(&self) -> Option<ApplyCoversRequest> {
        let job = self.job?;
        let books = self.ticked();
        if books.is_empty() {
            return None;
        }
        Some(ApplyCoversRequest { job, books })
    }

    /// The covers are replaced: the run is over. `ticked` is the number of books of the
    /// request.
    pub fn apply_replaced(&mut self, replaced: u32, ticked: usize) -> ReviewSaved {
        *self = FindCovers::default();
        ReviewSaved::new(applied_message(replaced, ticked))
    }
}

pub fn finished<'a>(before: &[Job], after: &'a [Job]) -> Vec<&'a Job> {
    crate::library::finished_jobs(before, after)
        .into_iter()
        .filter(|j| j.kind == JobKind::FindCovers)
        .collect()
}

pub fn any_running(jobs: &[Job]) -> bool {
    jobs.iter().any(|j| j.runs(JobKind::FindCovers))
}

pub fn size_text(size: CoverSize) -> String {
    format!(
        "{}\u{a0}×\u{a0}{}",
        grouped(size.width.into()),
        grouped(size.height.into())
    )
}

/// The sizes of a fetched cover, as "Fetch a cover" shows them under the cover
/// (`CoversFetch.dc.html`): the size of the fetched cover, then ", now 320 × 500" or
/// ", now no cover".
pub fn sizes(found: CoverSize, now: Option<CoverSize>) -> (String, String) {
    let now = match now {
        Some(size) => size_text(size),
        None => text!("covers-now-none").to_owned(),
    };
    (size_text(found), text!("covers-now", size = now))
}

/// The warning under the sizes of a fetched cover that is not taller than the current
/// cover (`CoversFetchSmaller.dc.html`).
pub fn smaller_warning(found: CoverSize, now: Option<CoverSize>) -> Option<&'static str> {
    now.filter(|now| found.is_shorter_than(*now))
        .map(|_| text!("covers-smaller"))
}

pub fn running_headline(job: &Job) -> String {
    text!(
        "covers-running-headline",
        done = grouped(job.done.into()),
        total = job.total,
        shown = grouped(job.total.into())
    )
}

/// The book that a running bulk fetch looks up now: "· now: Persuasion".
pub fn running_now(job: &Job) -> Option<String> {
    job.current
        .as_ref()
        .map(|now| text!("covers-running-now", title = now.as_str()))
}

/// The note under the headline of a run.
pub fn running_note() -> &'static str {
    text!("covers-running-note")
}

pub fn found_headline(found: &FoundCovers) -> String {
    let covers = found.changes.len() as u64;
    text!(
        "covers-found-headline",
        covers = covers,
        covers_shown = grouped(covers),
        books = found.looked(),
        books_shown = grouped(found.looked())
    )
}

fn kept_text(found: &FoundCovers) -> String {
    let mut parts = Vec::new();
    let chosen = found.kept_count(&CoverKept::Chosen) as u64;
    if chosen > 0 {
        parts.push(text!(
            "covers-kept-chosen",
            count = chosen,
            shown = grouped(chosen)
        ));
    }
    let no_taller = found.kept_count(&CoverKept::NoTaller) as u64;
    if no_taller > 0 {
        parts.push(text!(
            "covers-kept-no-taller",
            count = no_taller,
            shown = grouped(no_taller)
        ));
    }
    let not_found = found.kept_count(&CoverKept::NotFound) as u64;
    if not_found > 0 {
        parts.push(text!(
            "covers-kept-not-found",
            count = not_found,
            shown = grouped(not_found)
        ));
    }
    let failed = found.kept_count(&CoverKept::Failed(String::new())) as u64;
    if failed > 0 {
        parts.push(text!(
            "covers-kept-failed",
            count = failed,
            shown = grouped(failed)
        ));
    }
    ryn_text::join_sentences(parts)
}

pub fn found_detail(found: &FoundCovers) -> String {
    let kept = kept_text(found);
    let rest = text!("covers-until-review");
    if kept.is_empty() {
        rest.to_owned()
    } else {
        ryn_text::join_sentences([kept.as_str(), rest])
    }
}

pub fn none_message(found: &FoundCovers) -> String {
    let looked = found.looked();
    let none = text!("covers-none", count = looked, shown = grouped(looked));
    let chosen = found.kept_count(&CoverKept::Chosen) as u64;
    match chosen {
        0 => none,
        n => ryn_text::join_sentences([
            none,
            text!("covers-kept-chosen", count = n, shown = grouped(n)),
        ]),
    }
}

pub fn review_subtitle(found: &FoundCovers) -> String {
    let covers = found.changes.len() as u64;
    text!(
        "covers-review-subtitle",
        covers = covers,
        covers_shown = grouped(covers),
        books = found.looked(),
        books_shown = grouped(found.looked())
    )
}

pub fn change_sizes(change: &CoverChange) -> (String, String) {
    let (found, now) = sizes(change.found_size, change.current_size);
    (found, format!("{now} · {}", change.source_name))
}

pub fn kept_reason(reason: &CoverKept) -> String {
    match reason {
        CoverKept::Chosen => text!("covers-reason-chosen").to_owned(),
        CoverKept::NoTaller => text!("covers-reason-no-taller").to_owned(),
        CoverKept::NotFound => text!("covers-reason-not-found").to_owned(),
        CoverKept::Failed(reason) => text!("covers-reason-failed", reason = reason.as_str()),
    }
}

pub fn ticked_summary(ticked: usize, all: usize) -> String {
    text!(
        "covers-ticked",
        ticked = grouped(ticked as u64),
        count = all,
        shown = grouped(all as u64)
    )
}

pub fn apply_label(ticked: usize) -> String {
    match ticked {
        0 => text!("covers-replace").to_owned(),
        n => text!("covers-replace-count", count = n, shown = grouped(n as u64)),
    }
}

pub fn applied_message(replaced: u32, ticked: usize) -> String {
    let done = text!(
        "covers-replaced",
        count = replaced,
        shown = grouped(replaced.into())
    );
    let skipped = ticked.saturating_sub(replaced as usize);
    match skipped {
        0 => done,
        n => format!(
            "{done} {}",
            text!("covers-changed-since", count = n, shown = grouped(n as u64))
        ),
    }
}

/// The picture of the cover of `row` that a front end draws: its thumbnail, never the
/// cover file itself. The core gives a book a thumbnail if it can decode the cover within
/// the limits of a cover; a small cover is its own thumbnail. A cover without a thumbnail
/// can claim gigapixels, or be a link, a pipe, or a device, so a front end does not decode
/// it: the book draws as a book without a cover (`docs/security.md`, "Local storage").
pub fn picture(row: &ryn_api::BookRow) -> Option<&std::path::PathBuf> {
    row.thumb_path.as_ref()
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "picture_tests.rs"]
mod picture_tests;

#[cfg(test)]
#[path = "mod_failed_run_tests.rs"]
mod failed_run_tests;
