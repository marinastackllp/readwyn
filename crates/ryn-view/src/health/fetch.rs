//! The bulk fetches of Library health: the buttons of the checks, and "Fetch missing
//! details" with its notice and its review (`HealthMissingFetch.dc.html`,
//! `HealthMissingRunning.dc.html`, `HealthMissingFound.dc.html`,
//! `HealthMissingReview.dc.html`, `HealthSmallCoverFetch.dc.html`), and "Fetch missing
//! details…" of the selection bar (`LibrarySelectFetch.dc.html`). The texts of the
//! screens come from here; "Find better covers" keeps its own (`covers`).

use std::collections::HashSet;

use ryn_api::health::{
    Check, DetailField, DetailsChange, DetailsKept, FieldPick, FoundDetails, FoundField, FoundValue,
};
use ryn_api::{ApiResult, Job, JobId, JobKind, JobState, LibraryId};

use crate::covers::FindCovers;
pub use crate::covers::running_now;
use crate::state::{ViewState, grouped};

/// The button of the head of a check that starts its bulk fetch, if it has one. Only
/// Missing details and Small cover have one: the other checks need a decision of the
/// user for each book, or already fix every finding at once.
pub fn bulk_label(check: Check) -> Option<&'static str> {
    match check {
        Check::MissingDetails => Some(ryn_text::text!("health-fetch-fetch-missing-details")),
        Check::SmallCover => Some(crate::covers::button()),
        _ => None,
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct FetchDetails {
    pub job: Option<JobId>,
    pub library: Option<LibraryId>,
    pub found: Option<FoundDetails>,
    pub reviewing: bool,
    pub unticked: HashSet<FieldPick>,
}

impl FetchDetails {
    pub fn started(job: &Job) -> FetchDetails {
        FetchDetails {
            job: Some(job.id),
            library: Some(job.library.clone()),
            ..FetchDetails::default()
        }
    }

    pub fn running<'a>(&self, jobs: &'a [Job]) -> Option<&'a Job> {
        let id = self.job?;
        jobs.iter()
            .find(|j| j.id == id && j.runs(JobKind::FetchDetails))
    }

    /// The running job of this run, if it belongs to the library `current`: the panel
    /// shows its notice.
    pub fn running_in<'a>(&self, jobs: &'a [Job], current: Option<&LibraryId>) -> Option<&'a Job> {
        self.running(jobs)
            .filter(|job| Some(&job.library) == current)
    }

    /// True if the notice of the run shows: the run ended on `library`, and the notice was
    /// not closed. A run that found nothing shows its notice too, with the reasons
    /// (`HealthMissingNone.dc.html`).
    pub fn shows_found(&self, library: Option<&LibraryId>) -> bool {
        self.library.as_ref() == library && self.found.is_some()
    }

    /// True if the run found no value: its notice has no review.
    pub fn found_nothing(&self) -> bool {
        self.found.as_ref().is_some_and(|f| f.changes.is_empty())
    }

    pub fn ticked(&self) -> Vec<FieldPick> {
        self.found
            .iter()
            .flat_map(|f| &f.changes)
            .flat_map(|c| c.fields.iter().map(|f| pick(c, f)))
            .filter(|p| !self.unticked.contains(p))
            .collect()
    }

    pub fn toggle(&mut self, pick: FieldPick) {
        if !self.unticked.remove(&pick) {
            self.unticked.insert(pick);
        }
    }

    pub fn is_ticked(&self, pick: FieldPick) -> bool {
        !self.unticked.contains(&pick)
    }

    /// Takes a job that ended. The front end then reads what the run of this fetch found,
    /// also after a failure: the run keeps what it found before the fault, for the review.
    /// The front end shows the error of a failed run first.
    pub fn job_finished(&mut self, job: Job) -> DetailsJob {
        if self.job != Some(job.id) {
            return DetailsJob::Other;
        }
        if job.state == JobState::Failed {
            return DetailsJob::Failed(job.message.unwrap_or_else(|| {
                ryn_text::text!("health-fetch-search-details-stopped-error").into()
            }));
        }
        DetailsJob::Finished
    }

    /// Takes the reply of [`super::actions::details_jobs_finished`] for the job `id`. A run
    /// that found nothing keeps its notice too: it says why.
    pub fn apply_found(&mut self, found: FoundDetails, id: JobId) -> FoundApplied {
        if self.job != Some(id) {
            return FoundApplied::Stale;
        }
        self.found = Some(found);
        FoundApplied::Shown
    }

    /// [`Self::apply_found`] for a run that failed: its error shows already, and stays the
    /// only message. If the run found no value before the fault, it ends without a notice:
    /// it did not look at every book. If `reply` is an error, for example of a server that
    /// started again and has no such run, the run ends too.
    pub fn apply_found_of_failed(&mut self, reply: ApiResult<FoundDetails>, id: JobId) {
        if self.job != Some(id) {
            return;
        }
        match reply {
            Ok(found) if !found.changes.is_empty() => self.found = Some(found),
            _ => *self = FetchDetails::default(),
        }
    }

    /// The request of "Save" of the review. It is `None` if no run shows or if nothing is
    /// ticked.
    pub fn save_request(&self) -> Option<SaveDetailsRequest> {
        let job = self.job?;
        let picks = self.ticked();
        if picks.is_empty() {
            return None;
        }
        Some(SaveDetailsRequest { job, picks })
    }

    /// Takes the reply of [`super::actions::apply_details`]: the run ends.
    pub fn apply_saved_details(&mut self, stored: u32, ticked: usize) -> super::ReviewSaved {
        *self = FetchDetails::default();
        super::ReviewSaved::new(applied_message(stored, ticked))
    }
}

/// What [`super::actions::apply_details`] needs.
#[derive(Debug, Clone, PartialEq)]
pub struct SaveDetailsRequest {
    pub job: JobId,
    pub picks: Vec<FieldPick>,
}

/// The answer of [`FetchDetails::job_finished`].
#[derive(Debug, Clone, PartialEq)]
pub enum DetailsJob {
    /// The job is not the run of this fetch: nothing changes.
    Other,
    /// The run failed. The value is the error for the toast. The front end then reads what
    /// the run found before the fault ([`FetchDetails::apply_found_of_failed`]).
    Failed(String),
    /// The run finished: the front end reads what it found.
    Finished,
}

/// The answer of [`FetchDetails::apply_found`].
#[derive(Debug, Clone, PartialEq)]
pub enum FoundApplied {
    /// The answer is for a run that went: nothing changes.
    Stale,
    /// The notice of the run shows: the found details, or why the run found none.
    Shown,
}

/// The busy line while the bulk fetch of `check` starts.
pub fn starting_busy(check: Check) -> &'static str {
    match check {
        Check::SmallCover => ryn_text::text!("health-fetch-starting-search-covers"),
        _ => ryn_text::text!("health-fetch-starting-search-details"),
    }
}

/// Takes the reply of [`super::actions::start_health_fetch`]: the run of its kind starts,
/// and `job` replaces its old copy in `jobs`.
pub fn apply_fetch_started(
    details: &mut FetchDetails,
    covers: &mut FindCovers,
    jobs: &mut Vec<Job>,
    job: Job,
) {
    match job.kind {
        JobKind::FindCovers => *covers = FindCovers::started(&job),
        _ => *details = FetchDetails::started(&job),
    }
    jobs.retain(|j| j.id != job.id);
    jobs.push(job);
}

pub fn pick(change: &DetailsChange, field: &FoundField) -> FieldPick {
    FieldPick {
        book: change.book,
        field: field.field,
    }
}

pub fn finished<'a>(before: &[Job], after: &'a [Job]) -> Vec<&'a Job> {
    crate::library::finished_jobs(before, after)
        .into_iter()
        .filter(|j| j.kind == JobKind::FetchDetails)
        .collect()
}

pub fn any_running(jobs: &[Job]) -> bool {
    jobs.iter().any(|j| j.runs(JobKind::FetchDetails))
}

/// True if the buttons of the bulk fetches are off: a run of "Find better covers" or of
/// "Fetch missing details" is running, in any library. The window keeps one run of each
/// fetch (`ViewState::fetch_details`, `ViewState::find_covers`), so a second run would
/// take the notice and the review of the first.
pub fn bulk_blocked(jobs: &[Job]) -> bool {
    crate::covers::any_running(jobs) || any_running(jobs)
}

/// The running bulk fetch of another library than `current`, if `current` runs none. The
/// panel of `current` shows no notice of it.
fn bulk_blocked_elsewhere<'a>(jobs: &'a [Job], current: Option<&LibraryId>) -> Option<&'a Job> {
    let bulk = |job: &&Job| job.runs(JobKind::FetchDetails) || job.runs(JobKind::FindCovers);
    if jobs
        .iter()
        .filter(bulk)
        .any(|job| Some(&job.library) == current)
    {
        return None;
    }
    jobs.iter().find(bulk)
}

/// The second line of "Fetch missing details…" in the "…" menu of the selection bar
/// (`LibrarySelectFetch.dc.html`).
pub fn selection_line() -> &'static str {
    ryn_text::text!("health-fetch-selection-line")
}

impl ViewState {
    /// The request of "Fetch missing details…" of the "…" menu of the selection bar
    /// (`LibrarySelectFetch.dc.html`): the selected books and their library. `None` while a
    /// run of either bulk fetch goes on in any library ([`bulk_blocked`]), as
    /// `ViewState::find_covers_target`: the item is then off, and its tooltip is
    /// [`ViewState::bulk_blocked_tip`].
    pub fn fetch_details_target(&self) -> Option<crate::many::SelectionTarget> {
        if bulk_blocked(&self.library.extras.jobs) {
            return None;
        }
        self.selection_target()
    }

    /// The tooltip of the bulk buttons while a run of another library turns them off: the
    /// run and its library ("“Kids” is fetching missing details."). It is `None` while the
    /// buttons are on, and while the run is in the library that shows: its notice shows.
    pub fn bulk_blocked_tip(&self) -> Option<String> {
        let job = bulk_blocked_elsewhere(&self.library.extras.jobs, self.library.current.as_ref())?;
        let library = self.name_of_library(&job.library)?;
        let kind = if job.kind == JobKind::FindCovers {
            "covers"
        } else {
            "details"
        };
        Some(ryn_text::text!(
            "health-fetch-blocked-elsewhere",
            kind = kind,
            library = library.as_str()
        ))
    }
}

pub fn running_headline(job: &Job) -> String {
    ryn_text::text!(
        "health-fetch-running",
        done = grouped(job.done.into()),
        count = job.total,
        total = grouped(job.total.into())
    )
}

pub fn running_note() -> &'static str {
    ryn_text::text!("health-fetch-open-library-asks-one-request")
}

pub fn found_headline(found: &FoundDetails) -> String {
    ryn_text::text!(
        "health-fetch-found",
        fields = found.field_count(),
        fields_shown = grouped(found.field_count() as u64),
        books = grouped(found.changes.len() as u64),
        looked = found.looked(),
        looked_shown = grouped(found.looked())
    )
}

/// The lines of the books that stay: by reason, then the reason of each failure, once
/// (`core-source-busy`: "Google Books is busy. Try again in a few minutes.").
fn kept_text(found: &FoundDetails) -> String {
    let mut parts = Vec::new();
    let not_found = found.kept_count(&DetailsKept::NotFound);
    if not_found > 0 {
        parts.push(ryn_text::text!(
            "health-fetch-kept-not-found",
            count = not_found,
            shown = grouped(not_found as u64)
        ));
    }
    let no_values = found.kept_count(&DetailsKept::NoValues);
    if no_values > 0 {
        parts.push(ryn_text::text!(
            "health-fetch-kept-no-values",
            count = no_values,
            shown = grouped(no_values as u64)
        ));
    }
    let failed = found.kept_count(&DetailsKept::Failed(String::new()));
    if failed > 0 && !every_book_failed(found) {
        parts.push(ryn_text::text!(
            "health-fetch-kept-failed",
            count = failed,
            shown = grouped(failed as u64)
        ));
    }
    parts.extend(failure_reasons(found));
    ryn_text::join_sentences(parts)
}

/// The reason of each failed book, once, in the order of the run.
fn failure_reasons(found: &FoundDetails) -> Vec<String> {
    let mut reasons: Vec<String> = Vec::new();
    for kept in &found.kept {
        if let DetailsKept::Failed(reason) = &kept.reason
            && !reason.is_empty()
            && !reasons.contains(reason)
        {
            reasons.push(reason.clone());
        }
    }
    reasons
}

/// True if the run looked at books and the sources failed for each of them.
fn every_book_failed(found: &FoundDetails) -> bool {
    found.changes.is_empty()
        && !found.kept.is_empty()
        && found.kept_count(&DetailsKept::Failed(String::new())) == found.kept.len()
}

pub fn found_detail(found: &FoundDetails) -> String {
    let kept = kept_text(found);
    let rest = ryn_text::text!("health-fetch-nothing-changes-until-you-review");
    if kept.is_empty() {
        rest.to_owned()
    } else {
        ryn_text::join_sentences([kept.as_str(), rest])
    }
}

/// The headline of the notice of a run that found no value (`HealthMissingNone.dc.html`).
/// If the sources failed for every book, it says so; the detail gives the reasons.
pub fn none_message(found: &FoundDetails) -> String {
    let n = found.looked();
    if every_book_failed(found) {
        return ryn_text::text!("health-fetch-none-failed", count = n, shown = grouped(n));
    }
    ryn_text::text!("health-fetch-none", count = n, shown = grouped(n))
}

/// The detail of the notice of a run that found no value: why each book stays, and that
/// nothing changed.
pub fn none_detail(found: &FoundDetails) -> String {
    let kept = kept_text(found);
    let rest = ryn_text::text!("health-fetch-none-nothing-changed");
    if kept.is_empty() {
        rest.to_owned()
    } else {
        ryn_text::join_sentences([kept.as_str(), rest])
    }
}

pub fn review_subtitle(found: &FoundDetails) -> String {
    ryn_text::text!(
        "health-fetch-review-subtitle",
        fields = found.field_count(),
        fields_shown = grouped(found.field_count() as u64),
        books = found.changes.len(),
        books_shown = grouped(found.changes.len() as u64)
    )
}

pub fn field_label(field: DetailField) -> &'static str {
    match field {
        DetailField::Pages => ryn_text::text!("health-fetch-page-count"),
        DetailField::Genre => ryn_text::text!("health-fetch-genres"),
        DetailField::Published => ryn_text::text!("health-fetch-published-date"),
        _ => field.label(),
    }
}

/// The warning under a found cover lower than [`ryn_api::health::SMALL_COVER`]: Library
/// health lists it under Small cover after the save. The run already took the tallest
/// cover of the sources.
pub fn small_cover_warning(value: &FoundValue) -> Option<String> {
    let FoundValue::Cover { size, .. } = value else {
        return None;
    };
    let small = ryn_api::health::SMALL_COVER;
    (size.height < small).then(|| ryn_text::text!("health-fetch-small-cover", height = small))
}

pub fn value_text(value: &FoundValue) -> String {
    match value {
        FoundValue::Text(text) => text.clone(),
        FoundValue::Names(names) => ryn_text::join_list(names),
        FoundValue::Number(n) => grouped(u64::from(*n)),
        FoundValue::Cover { size, .. } => crate::covers::size_text(*size),
    }
}

pub fn kept_reason(reason: &DetailsKept) -> String {
    match reason {
        DetailsKept::NotFound => ryn_text::text!("health-fetch-no-source-knows-book").to_owned(),
        DetailsKept::NoValues => {
            ryn_text::text!("health-fetch-no-source-has-missing-fields").to_owned()
        }
        // The reason names each source that failed and what to do (`core-source-busy`).
        DetailsKept::Failed(error) => error.clone(),
    }
}

pub fn ticked_summary(ticked: usize, all: usize) -> String {
    ryn_text::text!(
        "health-fetch-ticked",
        ticked = grouped(ticked as u64),
        count = all,
        all = grouped(all as u64)
    )
}

pub fn apply_label(ticked: usize) -> String {
    match ticked {
        0 => ryn_text::text!("health-fetch-save-details").to_owned(),
        n => ryn_text::text!(
            "health-fetch-save-count",
            count = n,
            shown = grouped(n as u64)
        ),
    }
}

/// The toast after the review: "Saved 6 details." A field that got a value since the
/// fetch keeps it.
pub fn applied_message(stored: u32, ticked: usize) -> String {
    let done = ryn_text::text!(
        "health-fetch-saved",
        count = stored,
        shown = grouped(stored.into())
    );
    match ticked.saturating_sub(stored as usize) {
        0 => done,
        n => ryn_text::text!(
            "health-fetch-saved-kept",
            saved = done,
            count = n,
            shown = grouped(n as u64)
        ),
    }
}

#[cfg(test)]
#[path = "fetch_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "fetch_failed_run_tests.rs"]
mod failed_run_tests;
