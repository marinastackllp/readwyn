pub mod actions;

use std::collections::HashSet;

use ryn_api::{
    ApiResult, AppliedFound, BookId, CoverChange, CoverKept, CoverSize, FoundCovers, Job, JobId,
    JobKind, JobState, LibraryId,
};

use crate::health::ReviewSaved;
use crate::many::SelectionTarget;
use crate::state::{Notices, ViewState, grouped};
use ryn_text::text;

pub fn button() -> &'static str {
    text!("covers-button")
}

impl ViewState {
    pub fn find_covers_target(&self) -> Option<SelectionTarget> {
        if crate::health::fetch::bulk_blocked(&self.library.extras.jobs) {
            return None;
        }
        self.selection_target()
    }

    pub fn covers_here(&self) -> Option<&FindCovers> {
        self.find_covers.get(self.library.current.as_ref()?)
    }

    pub fn covers_here_mut(&mut self) -> Option<&mut FindCovers> {
        self.find_covers.get_mut(self.library.current.as_ref()?)
    }

    pub fn covers_of(&mut self, library: &LibraryId) -> &mut FindCovers {
        self.find_covers.entry(library.clone()).or_default()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApplyCoversRequest {
    pub job: JobId,
    pub books: Vec<BookId>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoversJobEnd {
    Other,
    Failed(JobId),
    Ended(JobId),
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CoversFound {
    pub load_health: bool,
    pub toast: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct FindCovers {
    pub job: Option<JobId>,
    pub library: Option<LibraryId>,
    pub found: Option<FoundCovers>,
    pub reviewing: bool,
    pub replacing: bool,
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

    pub fn take_over(&mut self, job: &Job) -> bool {
        if self.job.is_some() {
            return false;
        }
        *self = FindCovers::started(job);
        true
    }

    pub fn running<'a>(&self, jobs: &'a [Job]) -> Option<&'a Job> {
        let id = self.job?;
        jobs.iter()
            .find(|j| j.id == id && j.runs(JobKind::FindCovers))
    }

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

    pub fn apply_started(&mut self, job: Job, jobs: &mut Vec<Job>) {
        *self = FindCovers::started(&job);
        jobs.retain(|j| j.id != job.id);
        jobs.push(job);
    }

    pub fn apply_finished_job(&mut self, job: Job, notices: &mut Notices) -> CoversJobEnd {
        if self.job != Some(job.id) || self.library.as_ref() != Some(&job.library) {
            return CoversJobEnd::Other;
        }
        if job.state == JobState::Failed {
            notices.error(match job.message {
                Some(reason) => text!("covers-search-stopped", reason = reason.as_str()),
                None => text!("covers-search-error").into(),
            });
            return CoversJobEnd::Failed(job.id);
        }
        CoversJobEnd::Ended(job.id)
    }

    pub fn waits_for(&self, job: JobId) -> bool {
        self.job == Some(job)
    }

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

    /// No toast: the error of the run shows already. A failed run settles findings too, so Library
    /// health loads again.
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

    pub fn apply_covers_request(&self) -> Option<ApplyCoversRequest> {
        let job = self.job?;
        let books = self.ticked();
        if books.is_empty() {
            return None;
        }
        Some(ApplyCoversRequest { job, books })
    }

    pub fn begin_replace(&mut self) -> Option<ApplyCoversRequest> {
        if self.replacing {
            return None;
        }
        let request = self.apply_covers_request()?;
        self.replacing = true;
        Some(request)
    }

    pub fn apply_replaced(
        &mut self,
        job: JobId,
        reply: ApiResult<AppliedFound>,
    ) -> ApiResult<ReviewSaved> {
        if self.waits_for(job) {
            match &reply {
                Ok(_) => *self = FindCovers::default(),
                Err(_) => self.replacing = false,
            }
        }
        reply.map(|applied| ReviewSaved::new(applied_message(applied)))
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

pub fn sizes(found: CoverSize, now: Option<CoverSize>) -> (String, String) {
    let now = match now {
        Some(size) => size_text(size),
        None => text!("covers-now-none").to_owned(),
    };
    (size_text(found), text!("covers-now", size = now))
}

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

pub fn running_now(job: &Job) -> Option<String> {
    job.current
        .as_ref()
        .map(|now| text!("covers-running-now", title = now.as_str()))
}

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
    let chosen = found.kept_count(&CoverKept::Chosen) as u64;
    let failed = found.kept_count(&CoverKept::Failed(String::new())) as u64;
    let answered = found.looked().saturating_sub(failed);
    let mut parts = Vec::new();
    if answered > 0 || failed == 0 {
        parts.push(text!(
            "covers-none",
            count = answered,
            shown = grouped(answered)
        ));
    }
    if chosen > 0 {
        parts.push(text!(
            "covers-kept-chosen",
            count = chosen,
            shown = grouped(chosen)
        ));
    }
    if failed > 0 {
        parts.push(text!(
            "covers-kept-failed",
            count = failed,
            shown = grouped(failed)
        ));
    }
    ryn_text::join_sentences(parts)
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
        CoverKept::Failed(reason) => reason.clone(),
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

pub fn applied_message(applied: AppliedFound) -> String {
    let mut parts = vec![text!(
        "covers-replaced",
        count = applied.saved,
        shown = grouped(applied.saved.into())
    )];
    if applied.changed_since > 0 {
        parts.push(text!(
            "covers-changed-since",
            count = applied.changed_since,
            shown = grouped(applied.changed_since.into())
        ));
    }
    if applied.covers_gone > 0 {
        parts.push(text!(
            "covers-gone",
            count = applied.covers_gone,
            shown = grouped(applied.covers_gone.into())
        ));
    }
    ryn_text::join_sentences(parts)
}

/// Never the cover file: a cover without a thumbnail can claim gigapixels, or be a link, a pipe, or
/// a device.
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

#[cfg(test)]
#[path = "mod_replace_once_tests.rs"]
mod replace_once_tests;

#[cfg(test)]
#[path = "mod_no_answer_tests.rs"]
mod no_answer_tests;
