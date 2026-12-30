//! Reading-service sync.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

use std::collections::HashMap;
use std::fmt;

use ryn_api::{DeveloperKeyState, ReadingStatus, ServiceBookState, ServiceEdition, Timestamp};
use serde::{Deserialize, Serialize};

mod goodreads;
pub mod goodreads_export;
pub mod oauth;
mod plan;
mod remote_copy;
mod xml;

pub use goodreads::{GOODREADS_ID, GOODREADS_PACE, GoodreadsService};
pub use oauth::{OAuthClock, SystemOAuthClock};
pub use plan::{SyncPlan, date_read_goes, links, plan, status_of_new_book};
pub use remote_copy::{
    BOOKS_PER_PAGE, CHANGES_OVERLAP_MILLIS, FULL_READ_EVERY_MILLIS, LibraryRead, RemoteCopy,
    ShelfCount, read_library,
};

pub use ryn_http::NetFault;

/// A longer review in the list of Goodreads is an error, and the import of an export file leaves it
/// out. [`ryn_api::MAX_REVIEW`] gives the reason for the value.
pub const MAX_REVIEW: usize = if cfg!(test) {
    1 << 16
} else {
    ryn_api::MAX_REVIEW
};

/// A library of 100,000 books with titles, authors, and shelves of 300 bytes is 30 MB. Real reviews
/// add a few MB.
const MAX_LIBRARY_BYTES: usize = if cfg!(test) { 1 << 18 } else { 128 << 20 };

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Credentials {
    pub token: String,
    pub secret: String,
}

impl fmt::Debug for Credentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Not UI text: the debug form of a value.
        f.write_str("Credentials { .. }")
    }
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingAuth {
    pub url: String,
    pub token: String,
    pub secret: String,
}

impl fmt::Debug for PendingAuth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PendingAuth")
            .field("url", &self.url)
            .finish_non_exhaustive()
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct DeveloperKey {
    pub key: String,
    pub secret: String,
}

const PLACEHOLDER_KEY: &str = "PLACEHOLDER-DEVELOPER-KEY";
const PLACEHOLDER_SECRET: &str = "PLACEHOLDER-DEVELOPER-SECRET";

impl DeveloperKey {
    pub fn placeholder() -> Self {
        DeveloperKey {
            key: PLACEHOLDER_KEY.to_owned(),
            secret: PLACEHOLDER_SECRET.to_owned(),
        }
    }

    pub fn is_placeholder(&self) -> bool {
        self.key.trim().is_empty() || self.key == PLACEHOLDER_KEY
    }
}

impl fmt::Debug for DeveloperKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DeveloperKey")
            .field("placeholder", &self.is_placeholder())
            .finish_non_exhaustive()
    }
}

/// No message contains a token, a secret, or the developer key.
#[derive(Debug, thiserror::Error)]
pub enum SyncError {
    #[error("the sync service is not configured: {0}")]
    NotConfigured(String),
    #[error("no account is connected")]
    NotConnected,
    /// Not a fault of the network: too many redirects, or a body over its limit.
    #[error("network error: {0}")]
    Network(String),
    #[error("network error: {detail}")]
    Net { fault: NetFault, detail: String },
    #[error("the service answered with status {0}: {1}")]
    Status(u16, String),
    #[error("cannot read the service response: {0}")]
    Parse(String),
}

impl SyncError {
    pub fn stops_the_sync(&self) -> bool {
        matches!(
            self,
            SyncError::Status(401 | 403 | 429, _)
                | SyncError::Net { .. }
                | SyncError::NotConnected
                | SyncError::NotConfigured(_)
        )
    }

    pub fn net_fault(&self) -> Option<NetFault> {
        match self {
            SyncError::Net { fault, .. } => Some(*fault),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct BookState {
    pub status: Option<ReadingStatus>,
    pub shelves: Vec<String>,
    /// In quarter stars, 1 to 20.
    pub rating: Option<u8>,
    pub review: Option<String>,
    pub review_spoilers: bool,
    pub percent_read: Option<f32>,
    pub started_at: Option<Timestamp>,
    pub read_at: Option<Timestamp>,
}

impl BookState {
    pub fn normalized(&self) -> BookState {
        let mut state = self.clone();
        state.shelves.sort();
        state.shelves.dedup();
        state
    }

    pub fn shown(&self) -> ServiceBookState {
        let state = self.normalized();
        ServiceBookState {
            edition: None,
            status: state.status,
            shelves: state.shelves,
            rating: state.rating,
            review: state.review,
            review_spoilers: state.review_spoilers,
            read_at: state.read_at.map(day),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RemoteBook {
    pub remote_id: String,
    pub work_id: Option<String>,
    pub review_id: Option<String>,
    pub isbn13: Option<String>,
    pub title: String,
    pub authors: Vec<String>,
    pub state: BookState,
    /// `None` if the book is on the shelf of a [`ReadingStatus`].
    pub exclusive_shelf: Option<String>,
    pub review_cut: bool,
    /// The reads of this edition, with the open one.
    pub read_count: u32,
    pub updated_at: Option<Timestamp>,
}

impl RemoteBook {
    pub fn edition(&self) -> ServiceEdition {
        ServiceEdition {
            id: self.remote_id.clone(),
            title: self.title.clone(),
            isbn: self.isbn13.clone(),
        }
    }

    /// A change of the year 9999 on the service would win over each later change of the user.
    pub fn without_future_times(mut self, now: Timestamp) -> RemoteBook {
        let latest = Timestamp(now.0.saturating_add(CLOCK_SKEW_MILLIS));
        let past = |time: Option<Timestamp>| time.filter(|t| *t <= latest);
        self.updated_at = past(self.updated_at);
        self.state.started_at = past(self.state.started_at);
        self.state.read_at = past(self.state.read_at);
        self
    }
}

pub const CLOCK_SKEW_MILLIS: i64 = 24 * 60 * 60 * 1000;

pub trait SyncService: Send + Sync {
    fn id(&self) -> &'static str;
    fn name(&self) -> &'static str;
    /// The same as [`SyncService::id`]: the library finds the book of a base by it.
    fn identifier_scheme(&self) -> &'static str;
    fn developer_key(&self) -> DeveloperKeyState;
    /// Returns true if the key in use changed: the tokens of an account belong to the key that
    /// connected it.
    fn use_saved_key(&self, key: Option<DeveloperKey>) -> bool;
    fn changes_key(&self, key: Option<&DeveloperKey>) -> bool;
    fn check_key(&self, key: &DeveloperKey) -> Result<(), SyncError>;
    fn begin_auth(&self) -> Result<PendingAuth, SyncError>;
    fn finish_auth(&self, pending: &PendingAuth) -> Result<Credentials, SyncError>;
    fn find_remote_id(
        &self,
        credentials: &Credentials,
        isbn: &str,
    ) -> Result<Option<String>, SyncError>;
    fn work_ids(
        &self,
        credentials: &Credentials,
        book_ids: &[String],
    ) -> Result<HashMap<String, String>, SyncError>;
    fn fetch_library(&self, credentials: &Credentials) -> Result<Vec<RemoteBook>, SyncError>;
    fn account(&self, _credentials: &Credentials) -> Result<String, SyncError> {
        Ok(String::new())
    }
    /// `None` if the service gives no such list: then each read reads the whole list.
    fn shelf_counts(
        &self,
        _credentials: &Credentials,
    ) -> Result<Option<Vec<ShelfCount>>, SyncError> {
        Ok(None)
    }
    fn fetch_changed(
        &self,
        credentials: &Credentials,
        since: Timestamp,
    ) -> Result<Vec<RemoteBook>, SyncError> {
        Ok(self
            .fetch_library(credentials)?
            .into_iter()
            .filter(|b| b.updated_at.is_none_or(|t| t >= since))
            .collect())
    }
    fn fetch_shelf(
        &self,
        credentials: &Credentials,
        shelf: &str,
    ) -> Result<Vec<RemoteBook>, SyncError> {
        Ok(self
            .fetch_library(credentials)?
            .into_iter()
            .filter(|b| {
                b.state.status.is_some_and(|s| s.as_str() == shelf)
                    || b.state.shelves.iter().any(|s| s == shelf)
            })
            .collect())
    }
    fn push(
        &self,
        credentials: &Credentials,
        remote_id: &str,
        remote: Option<&RemoteBook>,
        local: &BookState,
    ) -> Result<(), SyncError>;
    /// `None` if the service gives no details of the edition.
    fn edition(
        &self,
        _credentials: &Credentials,
        _remote_id: &str,
    ) -> Result<Option<ServiceEdition>, SyncError> {
        Ok(None)
    }
    /// The entry keeps its state.
    fn switch_edition(
        &self,
        credentials: &Credentials,
        entry: &RemoteBook,
        to: &str,
    ) -> Result<(), SyncError>;
    fn send_progress(
        &self,
        credentials: &Credentials,
        remote_id: &str,
        percent: u8,
    ) -> Result<(), SyncError>;
}

fn day(at: Timestamp) -> Timestamp {
    const DAY: i64 = 86_400_000;
    Timestamp(at.0.div_euclid(DAY) * DAY)
}

pub(crate) fn dates_differ(a: Option<Timestamp>, b: Option<Timestamp>) -> bool {
    a.map(Timestamp::date_string) != b.map(Timestamp::date_string)
}

// fuzz_api start
#[doc(hidden)]
pub mod fuzz_api {
    pub use crate::goodreads::parse_goodreads_date;
    pub use crate::xml::parse as xml_parse;
}
// fuzz_api end

#[cfg(test)]
#[path = "lib_future_times_tests.rs"]
mod future_times_tests;
