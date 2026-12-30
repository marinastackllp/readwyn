//! Library storage.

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
#[cfg(any(test, feature = "test-support"))]
mod test_damage;
#[cfg(test)]
mod test_library;
#[cfg(any(test, feature = "test-support"))]
mod test_step;
pub mod upgrade;

pub use author_sort::{author_sort_key, is_unknown_author};
pub use blob::{BlobRef, BlobStore, copy_and_hash};
pub use cache::{
    AnnotationCapture, Cache, DeviceTime, Library3dRow, ReadingState, RegisteredDevice,
    ServiceBase, StoredSync, StoredWord, shown_name,
};
pub use cache::{BookScope, SmartSql, smart_sql};
pub use cache::{HealthRow, NotDuplicateMarks, StoredConversion, StoredFormat, UncheckedFile};
pub use cache::{StatsBook, StatsHighlight, StatsRead, StatsSession};
pub use event::Event;
pub use log::{LogRecord, SegmentWriter};
pub use store::{Clock, Store, SystemClock, highlight_versions};
#[cfg(any(test, feature = "test-support"))]
pub use test_clock::StepClock;
#[cfg(any(test, feature = "test-support"))]
pub use test_damage::damage_table;
#[cfg(any(test, feature = "test-support"))]
pub use test_step::at_each_read_of_highlight_versions;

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
    Cache(#[source] rusqlite::Error),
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

    pub fn fault(&self) -> Option<ryn_api::fault::Fault> {
        use ryn_api::fault::Fault;
        match self {
            StoreError::Io { path, source } => Fault::of_io(path, source),
            // SQLite names no cause for a file that it cannot open, and it says "read-only" also
            // after one failed write of its journal: `ryn_host::fault_probe` finds the cause.
            StoreError::Cache(rusqlite::Error::SqliteFailure(error, _)) => {
                Fault::of_sqlite(error.extended_code)
            }
            _ => None,
        }
    }

    /// For the user: [`std::fmt::Display`] gives paths and the words of the system.
    pub fn message(&self) -> String {
        use ryn_api::fault::Fault;
        match self {
            StoreError::Io { path, source } => ryn_api::fault::io_error(path, source).message,
            StoreError::Invalid(reason) => {
                ::log::warn!("the storage of a library refused a step: {reason}");
                Fault::FileFailed.message()
            }
            StoreError::Corrupt { path, line, .. } => {
                // The words of the parser can quote a note of the user.
                ::log::warn!("a damaged record: {}, line {line}", path.display());
                Fault::FileFailed.message()
            }
            StoreError::Cache(error) => self
                .fault()
                .unwrap_or_else(|| {
                    ::log::warn!("the cache of a library does not read or write: {error}");
                    Fault::FileFailed
                })
                .message(),
        }
    }
}

#[cfg(test)]
#[path = "lib_messages_tests.rs"]
mod messages_tests;
