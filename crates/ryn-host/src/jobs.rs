use std::path::PathBuf;
use std::sync::Arc;

use parking_lot::Mutex;
use ryn_api::{ApiResult, Job, JobId, JobKind, JobState, LibraryId};
use serde::Deserialize;

use crate::config::{Paths, Settings};

pub trait JobSlot<W>: Send + Sync {
    fn change(&self, f: &mut dyn FnMut(&mut Job));
    fn snapshot(&self) -> Job;
    /// Waits while the jobs are held.
    fn go_on(&self) -> bool;
    fn finish(&self, state: JobState, message: Option<String>);
    fn set_work(&self, work: Box<dyn Fn() -> W + Send + Sync>);
    fn spawn(self: Arc<Self>, name: &str, work: SlotWork<W>) -> ApiResult<()>;
    fn add_warnings(&self, warnings: Vec<String>);
    /// Runs once with the final state, before the list shows the job as ended. A job that stops for
    /// the hand-over does not run it: it goes on in another process.
    fn set_last_write(&self, write: Box<dyn FnOnce(JobState) -> ApiResult<()> + Send>);
    fn run_here(&self, work: &mut dyn FnMut(&Slot<W>));
    fn end_on_caller(&self);
}

pub type Slot<W> = dyn JobSlot<W>;

pub type SlotWork<W> = Box<dyn FnOnce(&Slot<W>) + Send>;

impl<W> Slot<W> {
    pub fn update(&self, f: impl FnOnce(&mut Job)) {
        let mut f = Some(f);
        self.change(&mut |job| {
            if let Some(f) = f.take() {
                f(job);
            }
        });
    }

    /// A job without it stops for good when the core gives up the libraries.
    pub fn can_move(&self, work: impl Fn() -> W + Send + Sync + 'static) {
        self.set_work(Box::new(work));
    }

    pub fn warn(&self, warnings: impl IntoIterator<Item = String>) {
        self.add_warnings(warnings.into_iter().collect());
    }

    pub fn at_end(&self, write: impl FnOnce(JobState) -> ApiResult<()> + Send + 'static) {
        self.set_last_write(Box::new(write));
    }
}

pub fn spawn<W>(
    name: &str,
    slot: Arc<Slot<W>>,
    work: impl FnOnce(&Slot<W>) + Send + 'static,
) -> ApiResult<()> {
    slot.spawn(name, Box::new(work))
}

pub fn run_on_caller<W>(slot: &Arc<Slot<W>>, work: impl FnOnce(&Slot<W>)) {
    let mut work = Some(work);
    slot.run_here(&mut |slot| {
        if let Some(work) = work.take() {
            work(slot);
        }
    });
}

pub struct OnCaller<W: 'static>(pub Arc<Slot<W>>);

impl<W: 'static> Drop for OnCaller<W> {
    fn drop(&mut self) {
        self.0.end_on_caller();
    }
}

/// The user names a job by its ID in a later command, so no process gives an ID that another one
/// gave.
#[derive(Default)]
pub struct JobIds {
    file: Option<PathBuf>,
    last: Mutex<u64>,
}

impl JobIds {
    pub fn new(file: PathBuf) -> JobIds {
        JobIds {
            file: Some(file),
            last: Mutex::new(0),
        }
    }

    /// A file that does not read or does not write stops no job: the ID is then new only in this
    /// process.
    pub fn next(&self) -> JobId {
        let mut last = self.last.lock();
        let kept = match self.file.as_ref().map(std::fs::read) {
            Some(Ok(bytes)) => Some(serde_json::from_slice(&bytes).unwrap_or(0)),
            Some(Err(e)) if e.kind() == std::io::ErrorKind::NotFound => Some(0),
            _ => None,
        };
        *last = (*last).max(kept.unwrap_or(0)).saturating_add(1);
        if let (Some(file), Some(_)) = (&self.file, kept) {
            let _ = crate::config::replace_file(file, last.to_string().as_bytes());
        }
        JobId(*last)
    }

    pub fn skip_to(&self, id: JobId) {
        let mut last = self.last.lock();
        *last = (*last).max(id.0);
    }
}

pub fn note_import(paths: &Paths, job: &Job) -> ApiResult<()> {
    Settings::update(paths, |settings| {
        let unseen = &mut settings.unseen_imports;
        if job.state == JobState::Running {
            unseen.insert(job.library.clone(), job.id);
        } else if unseen.get(&job.library).is_some_and(|id| *id <= job.id) {
            unseen.remove(&job.library);
        }
        Ok(())
    })
}

/// A plain [`Job`] reads a kind, a state, or a step of a newer version as `Other` or as no step.
/// Here it is an error, so that the list stays for the newer process that continues it.
pub fn strict_job<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<Job, D::Error> {
    use serde::de::Error;
    let value = serde_json::Value::deserialize(deserializer)?;
    let job: Job = serde_json::from_value(value.clone()).map_err(D::Error::custom)?;
    let newer_step = job.step.is_none() && value.get("step").is_some_and(|step| !step.is_null());
    if job.kind == JobKind::Other || job.state == JobState::Other || newer_step {
        // Not UI text: the error of a parser, for the log.
        return Err(D::Error::custom("a job of a newer version"));
    }
    Ok(job)
}

pub fn listed_jobs(bytes: &[u8]) -> Vec<(JobKind, LibraryId)> {
    #[derive(Deserialize)]
    struct Head {
        kind: JobKind,
        library: LibraryId,
    }
    #[derive(Deserialize)]
    struct Listed {
        job: Head,
    }
    serde_json::from_slice::<Vec<serde_json::Value>>(bytes)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|value| serde_json::from_value::<Listed>(value).ok())
        .filter(|listed| listed.job.kind != JobKind::Other)
        .map(|listed| (listed.job.kind, listed.job.library))
        .collect()
}

#[cfg(test)]
#[path = "jobs_unseen_imports_tests.rs"]
mod unseen_imports_tests;
