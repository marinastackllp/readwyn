use serde::{Deserialize, Serialize};

use crate::{Format, LibraryId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct JobId(pub u64);

/// The imports that this app started and whose end no window showed yet.
pub type UnseenImports = std::collections::BTreeMap<LibraryId, JobId>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum JobKind {
    Import,
    Compact,
    FindCovers,
    FetchDetails,
    #[serde(other)]
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum JobState {
    Running,
    Done,
    Stopped,
    Failed,
    #[serde(other)]
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ImportStep {
    Copying,
    Converting(Format),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Job {
    pub id: JobId,
    pub kind: JobKind,
    pub library: LibraryId,
    pub state: JobState,
    pub done: u32,
    pub total: u32,
    pub percent: u8,
    pub current: Option<String>,
    #[serde(default, deserialize_with = "crate::newer::known_or_none")]
    pub step: Option<ImportStep>,
    pub seconds_left: Option<u64>,
    pub message: Option<String>,
    pub warnings: Vec<String>,
    #[serde(default)]
    pub problem_books: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device: Option<JobDevice>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobDevice {
    pub name: String,
    pub here: bool,
}

impl Job {
    pub fn running(id: JobId, kind: JobKind, library: &LibraryId, total: u32) -> Job {
        Job {
            id,
            kind,
            library: library.clone(),
            state: JobState::Running,
            done: 0,
            total,
            percent: 0,
            current: None,
            step: None,
            seconds_left: None,
            message: None,
            warnings: Vec::new(),
            problem_books: 0,
            device: None,
        }
    }

    pub fn end(&mut self, state: JobState, message: Option<String>) {
        self.state = state;
        self.message = message;
        self.current = None;
        self.step = None;
        if state == JobState::Done {
            self.percent = 100;
            self.seconds_left = Some(0);
        }
    }

    pub fn runs_on(&self, library: &LibraryId) -> bool {
        self.library == *library && self.state == JobState::Running
    }

    pub fn runs(&self, kind: JobKind) -> bool {
        self.kind == kind && self.state == JobState::Running
    }
}
