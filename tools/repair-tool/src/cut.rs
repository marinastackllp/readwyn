//! The mark of a run of `tools/repair detect`: its start, and each part that has no record yet. A
//! run that is cut leaves its mark, so the next `list` and the next `detect` name those parts.

use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use crate::detectors::Outcome;
use crate::finding::{Observation, Why};

/// A result is saved when its part ends, so a run that is cut loses only the parts that did not
/// end.
pub trait Parts {
    fn split(&self, part: &str, by: Vec<String>);
    /// If the save fails, the parts of `outcome` have no result until a later save takes it, also
    /// if a later call names them again.
    fn end(&self, parts: &[String], outcome: Outcome);
}

#[derive(Default)]
pub struct Joined(Mutex<Outcome>);

impl Joined {
    pub fn outcome(self) -> Outcome {
        self.0.into_inner().unwrap_or_else(|p| p.into_inner())
    }
}

impl Parts for Joined {
    fn split(&self, _part: &str, _by: Vec<String>) {}

    fn end(&self, _parts: &[String], outcome: Outcome) {
        let mut all = self.0.lock().unwrap_or_else(|p| p.into_inner());
        all.join(outcome);
    }
}

pub struct Mark {
    path: PathBuf,
    start: String,
    left: Mutex<Vec<String>>,
}

impl Mark {
    pub fn new(path: PathBuf, start: String, parts: Vec<String>) -> Mark {
        Mark {
            path,
            start,
            left: Mutex::new(parts),
        }
    }

    pub fn write(&self) {
        self.change(|_| {});
    }

    pub fn split(&self, part: &str, by: Vec<String>) {
        self.change(|left| {
            if let Some(at) = left.iter().position(|p| p == part) {
                left.splice(at..=at, by);
            }
        });
    }

    pub fn ended(&self, parts: &[String]) {
        self.change(|left| left.retain(|p| !parts.contains(p)));
    }

    /// The end of the run. A part that has no record keeps the mark, and this gives those parts.
    pub fn finish(&self) -> Vec<String> {
        let left = self.left.lock().unwrap_or_else(|p| p.into_inner());
        if left.is_empty() {
            let _ = std::fs::remove_file(&self.path);
        }
        left.clone()
    }

    /// The lock also covers the write: two threads end their parts. The rename never leaves a half
    /// mark.
    fn change(&self, edit: impl FnOnce(&mut Vec<String>)) {
        let mut left = self.left.lock().unwrap_or_else(|p| p.into_inner());
        edit(&mut left);
        let mut text = format!("{}\n", self.start);
        for part in left.iter() {
            text.push_str(part);
            text.push('\n');
        }
        let new = self.path.with_extension("running.new");
        let _ = std::fs::write(&new, text).and_then(|()| std::fs::rename(&new, &self.path));
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cut {
    start: String,
    left: Vec<String>,
}

impl Cut {
    pub fn read(mark: &Path) -> Option<Cut> {
        let text = std::fs::read_to_string(mark).ok()?;
        let mut lines = text.lines().map(str::to_owned);
        Some(Cut {
            start: lines.next().unwrap_or_default(),
            left: lines.collect(),
        })
    }

    pub fn finding(&self) -> Observation {
        let why = Why::machine(format!(
            "the run of tools/repair detect that started at {} did not save each result. The parts \
             without a result: {}",
            self.start,
            if self.left.is_empty() {
                "its mark names none"
            } else {
                "see the next lines"
            }
        ));
        let mut seen = Observation::not_run("detect", "any", "run", "tools/repair detect", &why);
        seen.output.extend(self.lines());
        seen
    }

    pub fn lines(&self) -> Vec<String> {
        self.left
            .iter()
            .map(|part| {
                format!(
                    "not run: {part} (the run of tools/repair detect that started at {} saved no \
                     result of it)",
                    self.start
                )
            })
            .collect()
    }
}

/// A run that still runs holds its lock.
pub fn cut_lines(folder: &Path) -> Vec<String> {
    let mut marks: Vec<PathBuf> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|e| e == "running"))
        .collect();
    marks.sort();
    let ended = |mark: &PathBuf| {
        File::open(mark.with_extension("lock")).is_ok_and(|lock| lock.try_lock_shared().is_ok())
    };
    marks
        .iter()
        .filter(|mark| ended(mark))
        .filter_map(|mark| Cut::read(mark))
        .flat_map(|cut| cut.lines())
        .collect()
}

#[cfg(test)]
#[path = "cut_tests.rs"]
mod tests;
