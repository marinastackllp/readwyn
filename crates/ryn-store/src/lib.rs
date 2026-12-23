//! Library storage.
//!
//! The log is the source of truth. SQLite is a derived cache. See
//! `docs/information/storage.md`, "Never lose data of the user".
//!
//! A [`Store`] holds one library, or My Words: My Words has a log and a cache of the same
//! design, in its own folder.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

use std::io;
use std::path::{Path, PathBuf};

pub mod author_sort;
pub mod blob;
pub mod cache;
pub mod event;
pub mod log;
pub mod store;
#[cfg(any(test, feature = "test-support"))]
pub mod test_clock;
pub mod upgrade;

pub use author_sort::{author_sort_key, is_unknown_author};
pub use blob::{BlobRef, BlobStore, copy_and_hash};
pub use cache::{
    AnnotationCapture, Cache, Library3dRow, ReadingState, RegisteredDevice, ServiceBase,
    StoredSync, StoredWord, shown_name,
};
pub use cache::{BookScope, SmartSql, smart_sql};
pub use cache::{HealthRow, NotDuplicateMarks, StoredConversion, StoredFormat, UncheckedFile};
pub use cache::{StatsBook, StatsHighlight, StatsRead, StatsSession};
pub use event::Event;
pub use log::{LogRecord, SegmentWriter};
pub use store::{Clock, Store, SystemClock};
#[cfg(any(test, feature = "test-support"))]
pub use test_clock::StepClock;

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("{path}: {source}")]
    Io { path: PathBuf, source: io::Error },
    #[error("{path}, line {line}: {message}")]
    Corrupt {
        path: PathBuf,
        line: usize,
        message: String,
    },
    #[error("cache: {0}")]
    Cache(#[from] rusqlite::Error),
    #[error("{0}")]
    Invalid(String),
}

impl StoreError {
    pub fn io(path: &Path, source: io::Error) -> StoreError {
        StoreError::Io {
            path: path.to_owned(),
            source,
        }
    }

    /// The fault of the computer that gave this error, if one did: an error of a
    /// file, or an error of SQLite that a full disk, a disk error, a missing permission, or
    /// low memory gave.
    pub fn fault(&self) -> Option<ryn_api::fault::Fault> {
        use ryn_api::fault::Fault;
        match self {
            StoreError::Io { path, source } => Fault::of_io(path, source),
            // SQLite names no cause for a file that it cannot open, and it says "read-only"
            // also after one failed write of its journal. The core finds the cause with a
            // probe of the folders (`ryn_host::fault_probe`).
            StoreError::Cache(rusqlite::Error::SqliteFailure(error, _)) => {
                Fault::of_sqlite(error.extended_code)
            }
            _ => None,
        }
    }
}
