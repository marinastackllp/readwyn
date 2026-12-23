//! The jobs that run in the background on the server: an import, a compaction, "Find better
//! covers", and "Fetch missing details".

use serde::{Deserialize, Serialize};

use crate::{Format, LibraryId};

/// The identifier of a job. It is unique while the server runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct JobId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum JobKind {
    Import,
    Compact,
    /// "Find better covers" on a selection of books ([`crate::FoundCovers`]).
    FindCovers,
    /// "Fetch missing details" on the findings of Missing details
    /// ([`crate::health::FoundDetails`]).
    FetchDetails,
    /// A kind of a newer server (`docs/engine/server.md`, "Versions"). The list of the jobs
    /// shows it as a task with its progress, and offers no action of a known kind for it.
    #[serde(other)]
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum JobState {
    Running,
    Done,
    /// The user stopped the job. A stopped import keeps the books that arrived; a
    /// stopped compaction changed nothing.
    Stopped,
    /// The job stopped on an error: [`Job::message`].
    Failed,
    /// A state of a newer server (`docs/engine/server.md`, "Versions"). The job is not
    /// running for this app: it waits for no end of it, and shows it as ended.
    #[serde(other)]
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ImportStep {
    /// It copies the files, the cover, and the details of the book.
    Copying,
    /// It converts a file of this format to EPUB 3.
    Converting(Format),
}

/// A job that runs in the background on the server: an import or a compaction.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Job {
    pub id: JobId,
    pub kind: JobKind,
    pub library: LibraryId,
    pub state: JobState,
    /// Import: the books that arrived. Find covers: the books checked. Compaction: 0.
    pub done: u32,
    /// Import: the books of the calibre library. Find covers: the selected books.
    /// Compaction: 0.
    pub total: u32,
    /// The share of the work done, 0 to 100.
    pub percent: u8,
    /// Import and find covers: the title of the current book.
    pub current: Option<String>,
    /// Import: what the import does with the current book. A step of a newer server
    /// reads as `None`.
    #[serde(default, deserialize_with = "crate::newer::known_or_none")]
    pub step: Option<ImportStep>,
    /// The estimated time left, in seconds, once the job can tell. Import: the estimate of the
    /// remaining books, scaled by the time that the books of this run took.
    pub seconds_left: Option<u64>,
    pub message: Option<String>,
    /// Import: the problems with single books, for example a missing file. A book can
    /// have several.
    pub warnings: Vec<String>,
    /// Import: the number of books with one or more warnings.
    #[serde(default)]
    pub problem_books: u32,
    /// Import: the e-reader that the books come from. `None` for an import from calibre.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device: Option<JobDevice>,
}

/// The e-reader of an import.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobDevice {
    pub name: String,
    /// True for an e-reader of this computer. The client makes it false in a job of another
    /// computer.
    pub here: bool,
}

impl Job {
    /// A job of `kind` on `library` that starts now, with `total` books to do.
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

    /// The job ends in `state`. A job that is done has 100 percent and no time left.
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

    /// True if the job runs on `library`.
    pub fn runs_on(&self, library: &LibraryId) -> bool {
        self.library == *library && self.state == JobState::Running
    }

    pub fn runs(&self, kind: JobKind) -> bool {
        self.kind == kind && self.state == JobState::Running
    }
}
