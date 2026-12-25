use std::path::PathBuf;
use std::sync::Arc;

use parking_lot::Mutex;
use ryn_api::{Job, JobState, Timestamp};
use ryn_store::Clock;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::jobs::strict_job;
use crate::shared_work::END_STAYS;

#[derive(Debug, Serialize, Deserialize)]
pub struct Ended<W> {
    pub at: Timestamp,
    #[serde(deserialize_with = "strict_job")]
    pub job: Job,
    pub work: Option<W>,
}

#[derive(Default)]
pub struct EndedJobs {
    file: Option<(PathBuf, Arc<dyn Clock>)>,
    waiting: Mutex<Waiting>,
}

/// Only the process that holds the libraries writes the file. Until then, its jobs wait here.
#[derive(Default)]
struct Waiting {
    holds: bool,
    jobs: Vec<Value>,
}

/// A clock that was wrong can have given a time in the future: it must not keep a job for longer.
fn is_fresh(entry: &Value, now: Timestamp) -> bool {
    let at = entry["at"].as_i64().unwrap_or(0);
    u128::from(at.abs_diff(now.0)) < END_STAYS.as_millis()
}

fn replace_in(all: &mut Vec<Value>, entry: Value) {
    all.retain(|old| old["job"]["id"] != entry["job"]["id"]);
    all.push(entry);
}

impl EndedJobs {
    pub fn new(file: PathBuf, clock: Arc<dyn Clock>) -> EndedJobs {
        EndedJobs {
            file: Some((file, clock)),
            waiting: Mutex::default(),
        }
    }

    pub fn add<W: Serialize>(&self, job: &Job, work: Option<W>) {
        let Some((_, clock)) = &self.file else {
            return;
        };
        let (at, job) = (clock.now(), job.clone());
        let mut waiting = self.waiting.lock();
        match serde_json::to_value(Ended { at, job, work }) {
            Ok(entry) => replace_in(&mut waiting.jobs, entry),
            // Not UI text: a line of the log.
            Err(error) => log::warn!("the end of a job is not kept: {error}"),
        }
        if waiting.holds {
            self.write(&mut waiting);
        }
    }

    /// Call it when this process holds the libraries. Each later end goes into the file at once.
    pub fn take_over<W: DeserializeOwned>(&self) -> Vec<Ended<W>> {
        let mut waiting = self.waiting.lock();
        waiting.holds = true;
        // An entry of a newer version does not read here. It stays in the file for its time.
        self.write(&mut waiting)
            .into_iter()
            .filter_map(|entry| serde_json::from_value::<Ended<W>>(entry).ok())
            .filter(|ended| ended.job.state != JobState::Running)
            .collect()
    }

    /// Call it before this process gives up the libraries.
    pub fn hand_over(&self) {
        let mut waiting = self.waiting.lock();
        waiting.holds = false;
        if !waiting.jobs.is_empty() {
            self.write(&mut waiting);
        }
    }

    fn write(&self, waiting: &mut Waiting) -> Vec<Value> {
        let Some((file, clock)) = &self.file else {
            return Vec::new();
        };
        let old = match std::fs::read(file) {
            Ok(bytes) => Some(bytes),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(error) => {
                log::warn!("{} does not read: {error}", file.display());
                return waiting.jobs.clone();
            }
        };
        let mut all: Vec<Value> = old
            .as_ref()
            .and_then(|bytes| serde_json::from_slice(bytes).ok())
            .unwrap_or_default();
        for entry in &waiting.jobs {
            replace_in(&mut all, entry.clone());
        }
        let now = clock.now();
        all.retain(|entry| is_fresh(entry, now));
        if all.is_empty() && old.is_none() {
            waiting.jobs.clear();
            return all;
        }
        let json = Value::Array(all.clone()).to_string();
        match crate::config::write_if_changed(file, json.as_bytes()) {
            Ok(_) => waiting.jobs.clear(),
            // Not UI text: a line of the log.
            Err(error) => log::warn!("the ended jobs are not kept: {}", error.message),
        }
        all
    }
}

#[cfg(test)]
#[path = "ended_jobs_tests.rs"]
mod tests;
