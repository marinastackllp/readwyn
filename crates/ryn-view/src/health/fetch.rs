use std::collections::{BTreeSet, HashSet};

use ryn_api::health::{
    Check, DetailField, DetailsChange, DetailsKept, FieldPick, FoundDetails, FoundField, FoundValue,
};
use ryn_api::{ApiResult, AppliedFound, BookId, Job, JobId, JobKind, JobState, LibraryId};

use crate::covers::FindCovers;
pub use crate::covers::running_now;
use crate::many::SelectionTarget;
use crate::state::{ViewState, grouped};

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
    pub saving: bool,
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

    pub fn take_over(&mut self, job: &Job) -> bool {
        if self.job.is_some() {
            return false;
        }
        *self = FetchDetails::started(job);
        true
    }

    pub fn running<'a>(&self, jobs: &'a [Job]) -> Option<&'a Job> {
        let id = self.job?;
        jobs.iter()
            .find(|j| j.id == id && j.runs(JobKind::FetchDetails))
    }

    pub fn running_in<'a>(&self, jobs: &'a [Job], current: Option<&LibraryId>) -> Option<&'a Job> {
        self.running(jobs)
            .filter(|job| Some(&job.library) == current)
    }

    pub fn shows_found(&self, library: Option<&LibraryId>) -> bool {
        self.library.as_ref() == library && self.found.is_some()
    }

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

    pub fn job_finished(&mut self, job: Job) -> DetailsJob {
        if self.job != Some(job.id) || self.library.as_ref() != Some(&job.library) {
            return DetailsJob::Other;
        }
        if job.state == JobState::Failed {
            return DetailsJob::Failed(match job.message {
                Some(reason) => {
                    ryn_text::text!("health-fetch-details-stopped", reason = reason.as_str())
                }
                None => ryn_text::text!("health-fetch-search-details-stopped-error").into(),
            });
        }
        DetailsJob::Finished
    }

    pub fn apply_found(&mut self, found: FoundDetails, id: JobId) -> FoundApplied {
        if self.job != Some(id) {
            return FoundApplied::Stale;
        }
        self.found = Some(found);
        FoundApplied::Shown
    }

    pub fn apply_found_of_failed(&mut self, reply: ApiResult<FoundDetails>, id: JobId) {
        if self.job != Some(id) {
            return;
        }
        match reply {
            Ok(found) if !found.changes.is_empty() => self.found = Some(found),
            _ => *self = FetchDetails::default(),
        }
    }

    pub fn save_request(&self) -> Option<SaveDetailsRequest> {
        let job = self.job?;
        let picks = self.ticked();
        if picks.is_empty() {
            return None;
        }
        Some(SaveDetailsRequest { job, picks })
    }

    pub fn begin_save(&mut self) -> Option<SaveDetailsRequest> {
        if self.saving {
            return None;
        }
        let request = self.save_request()?;
        self.saving = true;
        Some(request)
    }

    pub fn apply_saved_details(
        &mut self,
        job: JobId,
        reply: ApiResult<AppliedFound>,
    ) -> ApiResult<super::ReviewSaved> {
        if self.job == Some(job) {
            match &reply {
                Ok(_) => *self = FetchDetails::default(),
                Err(_) => self.saving = false,
            }
        }
        reply.map(|applied| super::ReviewSaved::new(applied_message(applied)))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SaveDetailsRequest {
    pub job: JobId,
    pub picks: Vec<FieldPick>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum DetailsJob {
    Other,
    /// The error for the toast. The front end then still reads what the run found before the fault.
    Failed(String),
    Finished,
}

#[derive(Debug, Clone, PartialEq)]
pub enum FoundApplied {
    Stale,
    Shown,
}

pub fn starting_busy(check: Check) -> &'static str {
    match check {
        Check::SmallCover => ryn_text::text!("health-fetch-starting-search-covers"),
        _ => ryn_text::text!("health-fetch-starting-search-details"),
    }
}

pub fn apply_fetch_started(
    details: &mut FetchDetails,
    covers: &mut FindCovers,
    jobs: &mut Vec<Job>,
    job: Job,
) {
    if job.kind == JobKind::FindCovers {
        return covers.apply_started(job, jobs);
    }
    *details = FetchDetails::started(&job);
    jobs.retain(|j| j.id != job.id);
    jobs.push(job);
}

#[derive(Debug, Clone, PartialEq)]
pub enum BulkStart {
    Check(LibraryId, Check),
    Details(SelectionTarget),
    Covers(SelectionTarget),
}

impl BulkStart {
    pub fn busy(&self) -> &'static str {
        match self {
            BulkStart::Check(_, check) => starting_busy(*check),
            BulkStart::Details(_) => starting_busy(Check::MissingDetails),
            BulkStart::Covers(_) => ryn_text::text!("covers-starting"),
        }
    }

    /// The check, or the books that the user selected.
    pub fn target(&self) -> (Option<Check>, Option<BTreeSet<BookId>>) {
        match self {
            BulkStart::Check(_, check) => (Some(*check), None),
            BulkStart::Details(target) | BulkStart::Covers(target) => {
                (None, Some(target.sorted_books()))
            }
        }
    }

    pub fn library(&self) -> &LibraryId {
        match self {
            BulkStart::Check(library, _) => library,
            BulkStart::Details(target) | BulkStart::Covers(target) => &target.library,
        }
    }

    fn finds_covers(&self) -> bool {
        matches!(
            self,
            BulkStart::Covers(_) | BulkStart::Check(_, Check::SmallCover)
        )
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ReplaceFound {
    start: BulkStart,
    found: usize,
}

impl ReplaceFound {
    fn kind(&self) -> &'static str {
        if self.start.finds_covers() {
            "covers"
        } else {
            "details"
        }
    }

    pub fn title(&self) -> String {
        ryn_text::text!("health-fetch-replace-title", kind = self.kind())
    }

    pub fn text(&self) -> String {
        ryn_text::text!(
            "health-fetch-replace-text",
            kind = self.kind(),
            count = self.found,
            shown = grouped(self.found as u64)
        )
    }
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

/// A run in any library blocks: Open Library asks for one request a second, and two runs together
/// would send more.
pub fn bulk_blocked(jobs: &[Job]) -> bool {
    crate::covers::any_running(jobs) || any_running(jobs)
}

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

pub fn selection_line() -> &'static str {
    ryn_text::text!("health-fetch-selection-line")
}

impl ViewState {
    pub fn fetch_details_target(&self) -> Option<SelectionTarget> {
        if bulk_blocked(&self.library.extras.jobs) {
            return None;
        }
        self.selection_target()
    }

    pub fn details_here(&self) -> Option<&FetchDetails> {
        self.fetch_details.get(self.library.current.as_ref()?)
    }

    pub fn details_here_mut(&mut self) -> Option<&mut FetchDetails> {
        self.fetch_details.get_mut(self.library.current.as_ref()?)
    }

    pub fn details_of(&mut self, library: &LibraryId) -> &mut FetchDetails {
        self.fetch_details.entry(library.clone()).or_default()
    }

    /// `None` if the run waits for the answer to [`ViewState::replace_found`].
    pub fn begin_bulk(&mut self, start: BulkStart) -> Option<BulkStart> {
        let found = self.not_reviewed(&start);
        if found == 0 {
            return Some(start);
        }
        self.replace_found = Some(ReplaceFound { start, found });
        None
    }

    fn not_reviewed(&self, start: &BulkStart) -> usize {
        let library = start.library();
        if start.finds_covers() {
            let run = self.find_covers.get(library);
            let found = run.and_then(|run| run.found.as_ref());
            found.map_or(0, |found| found.changes.len())
        } else {
            let run = self.fetch_details.get(library);
            let found = run.and_then(|run| run.found.as_ref());
            found.map_or(0, FoundDetails::field_count)
        }
    }

    pub fn confirm_replace_found(&mut self) -> Option<BulkStart> {
        self.replace_found.take().map(|asked| asked.start)
    }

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

pub fn none_message(found: &FoundDetails) -> String {
    let n = found.looked();
    if every_book_failed(found) {
        return ryn_text::text!("health-fetch-none-failed", count = n, shown = grouped(n));
    }
    ryn_text::text!("health-fetch-none", count = n, shown = grouped(n))
}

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

pub fn applied_message(applied: AppliedFound) -> String {
    let mut message = ryn_text::text!(
        "health-fetch-saved",
        count = applied.saved,
        shown = grouped(applied.saved.into())
    );
    if applied.changed_since > 0 {
        message = ryn_text::text!(
            "health-fetch-saved-left-out",
            saved = message,
            count = applied.changed_since,
            shown = grouped(applied.changed_since.into())
        );
    }
    if applied.covers_gone > 0 {
        let gone = ryn_text::text!(
            "health-fetch-covers-gone",
            count = applied.covers_gone,
            shown = grouped(applied.covers_gone.into())
        );
        message = ryn_text::join_sentences([message, gone]);
    }
    message
}

#[cfg(test)]
#[path = "fetch_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "fetch_failed_run_tests.rs"]
mod failed_run_tests;

#[cfg(test)]
#[path = "fetch_save_once_tests.rs"]
mod save_once_tests;
