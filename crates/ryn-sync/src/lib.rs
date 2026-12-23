//! Reading-service sync.
//!
//! [`SyncService`] is the interface that each reading service implements. Code outside an
//! implementation uses only this interface, [`BookState`], [`RemoteBook`], and [`plan`].
//! [`GoodreadsService`] is the first implementation.
//!
//! This crate does not store anything. The caller stores [`Credentials`] in the Keychain and
//! stores the last sync time per book.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

use std::collections::HashMap;
use std::fmt;

use ryn_api::{DeveloperKeyState, ReadingStatus, ServiceBookState, Timestamp};
use serde::{Deserialize, Serialize};

mod goodreads;
pub mod goodreads_export;
pub mod oauth;
mod plan;
mod remote_copy;
mod xml;

pub use goodreads::{GOODREADS_ID, GOODREADS_PACE, GoodreadsService};
pub use oauth::{OAuthClock, SystemOAuthClock};
pub use plan::{SyncPlan, links, plan};
pub use remote_copy::{
    BOOKS_PER_PAGE, CHANGES_OVERLAP_MILLIS, FULL_READ_EVERY_MILLIS, LibraryRead, RemoteCopy,
    ShelfCount, read_library,
};

pub use ryn_api::MAX_REVIEW;
pub use ryn_http::NetFault;

/// The most bytes of text that one fetch of a library keeps: 128 MiB. A library of 100,000
/// books (the most that a fetch takes) with a title, authors, and shelves of 300 bytes is
/// 30 MB; real reviews add a few MB. Over the limit, the fetch fails (`docs/security.md`).
pub const MAX_LIBRARY_BYTES: usize = 128 << 20;

/// The user tokens for one service account. The caller stores them in the Keychain.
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

/// An authorization that the user has not finished yet. The user opens `url` in a browser
/// and allows access. Then the caller calls [`SyncService::finish_auth`].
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

/// The developer key of a service: the key that the user saved in the app, or the key of
/// local configuration. No real key is in the repository.
#[derive(Clone, PartialEq, Eq)]
pub struct DeveloperKey {
    pub key: String,
    pub secret: String,
}

const PLACEHOLDER_KEY: &str = "PLACEHOLDER-DEVELOPER-KEY";
const PLACEHOLDER_SECRET: &str = "PLACEHOLDER-DEVELOPER-SECRET";

impl DeveloperKey {
    /// The key to use until the owner configures a real key. A service with this key
    /// sends no request and returns [`SyncError::NotConfigured`].
    pub fn placeholder() -> Self {
        DeveloperKey {
            key: PLACEHOLDER_KEY.to_owned(),
            secret: PLACEHOLDER_SECRET.to_owned(),
        }
    }

    /// True for the placeholder key and for an empty key.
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

/// A sync failure. No message contains a token, a secret, or the developer key.
#[derive(Debug, thiserror::Error)]
pub enum SyncError {
    #[error("the sync service is not configured: {0}")]
    NotConfigured(String),
    #[error("no account is connected")]
    NotConnected,
    /// A failure of the request that is not a fault of the network, for example too many
    /// redirects or a body over its limit.
    #[error("network error: {0}")]
    Network(String),
    /// A fault of the network ([`NetFault`]) stopped the request, or the web page of a
    /// portal came in place of the answer. The caller gives the user the message of the
    /// fault (`docs/storage.md`, "Faults of the network"). `detail` is for developers.
    #[error("network error: {detail}")]
    Net { fault: NetFault, detail: String },
    #[error("the service answered with status {0}: {1}")]
    Status(u16, String),
    #[error("cannot read the service response: {0}")]
    Parse(String),
}

impl SyncError {
    /// True if the error is of the account or of the connection, not of one book: a
    /// refusal of the access (401, 403), too many requests (429), no account or no key, and
    /// a fault of the network (a lost connection, a time limit, no network, a portal). The
    /// next request of a sync would fail in the same way, so the sync stops
    /// (`docs/library/sync-services.md`, "When the sync stops").
    pub fn stops_the_sync(&self) -> bool {
        matches!(
            self,
            SyncError::Status(401 | 403 | 429, _)
                | SyncError::Net { .. }
                | SyncError::NotConnected
                | SyncError::NotConfigured(_)
        )
    }

    /// The fault of the network that stopped the request, if it was one.
    pub fn net_fault(&self) -> Option<NetFault> {
        match self {
            SyncError::Net { fault, .. } => Some(*fault),
            _ => None,
        }
    }
}

/// The service-independent view of one book's reading data.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct BookState {
    /// The exclusive shelf.
    pub status: Option<ReadingStatus>,
    /// The non-exclusive shelves, sorted and without duplicates.
    pub shelves: Vec<String>,
    /// The rating in quarter stars, 1 to 20 (`ryn_api::rating`). Goodreads keeps quarter
    /// stars too (`docs/library/sync-services.md`, "Facts of the Goodreads API").
    pub rating: Option<u8>,
    pub review: Option<String>,
    /// The review contains spoilers. It goes with the review.
    pub review_spoilers: bool,
    /// The reading progress, 0 to 100. Services do not return it, and the sync never sends
    /// it: [`SyncService::send_progress`] sends it.
    pub percent_read: Option<f32>,
    pub started_at: Option<Timestamp>,
    pub read_at: Option<Timestamp>,
}

impl BookState {
    /// A copy with the shelves sorted and without duplicates.
    pub fn normalized(&self) -> BookState {
        let mut state = self.clone();
        state.shelves.sort();
        state.shelves.dedup();
        state
    }

    /// The fields that a service keeps, as the review of a sync shows them: the shelves
    /// sorted, and the date read at midnight UTC of its day. A difference of `started_at`
    /// or of `percent_read` alone is no change that the review shows.
    pub fn shown(&self) -> ServiceBookState {
        let state = self.normalized();
        ServiceBookState {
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
    /// The service's book id. The library keeps it under [`SyncService::identifier_scheme`].
    pub remote_id: String,
    /// The service's id of the work of this edition: all editions of one book share it. `None`
    /// if the shelves do not name it ([`SyncService::work_ids`] asks for it).
    pub work_id: Option<String>,
    /// The service's id for the user's entry of this book, if the service has one.
    pub review_id: Option<String>,
    pub isbn13: Option<String>,
    pub title: String,
    pub authors: Vec<String>,
    pub state: BookState,
    pub updated_at: Option<Timestamp>,
}

impl RemoteBook {
    /// The book without each time after `now`: the time of its last change, of the start,
    /// and of the finish of its read. The service sets these times, and a time after now is
    /// no time (`docs/security.md`, "Outbound connections"). A change of the year 9999 would
    /// count as newer than each later sync (rule 4 of [`plan`]), so the remote state would
    /// win over each change of the user for good; and a read of that year would reach a
    /// device as a date that it cannot read.
    pub fn without_future_times(mut self, now: Timestamp) -> RemoteBook {
        // The clock of the service and the clock of this computer can differ a little.
        let latest = Timestamp(now.0.saturating_add(CLOCK_SKEW_MILLIS));
        let past = |time: Option<Timestamp>| time.filter(|t| *t <= latest);
        self.updated_at = past(self.updated_at);
        self.state.started_at = past(self.state.started_at);
        self.state.read_at = past(self.state.read_at);
        self
    }
}

/// How far a time of a service may be after the clock of this computer and still count
/// (one day): the two clocks can differ, and a change made a moment ago on the service must
/// not be lost.
pub const CLOCK_SKEW_MILLIS: i64 = 24 * 60 * 60 * 1000;

pub trait SyncService: Send + Sync {
    /// A stable id, for example `"goodreads"`.
    fn id(&self) -> &'static str;
    fn name(&self) -> &'static str;
    /// The identifier scheme that holds this service's book id in the library ("goodreads").
    /// It is the [`SyncService::id`]: the library finds the book of a base by it.
    fn identifier_scheme(&self) -> &'static str;
    /// Where the developer key in use comes from: the configuration, the key that the user
    /// saved, or none.
    fn developer_key(&self) -> DeveloperKeyState;
    /// Uses `key`, a key that the user saved, instead of the key of the configuration.
    /// `None` returns to the key of the configuration. Returns true if the key in use
    /// changed: the tokens of an account belong to the key that connected it.
    fn use_saved_key(&self, key: Option<DeveloperKey>) -> bool;
    /// True if [`SyncService::use_saved_key`] with `key` would change the key in use. The
    /// key in use stays. The core asks first, so that it can forget the tokens of the old
    /// key before it changes anything else.
    fn changes_key(&self, key: Option<&DeveloperKey>) -> bool;
    /// Checks `key` with the service: one request that `key` signs. The key in use stays.
    fn check_key(&self, key: &DeveloperKey) -> Result<(), SyncError>;
    /// Starts the authorization. The user opens [`PendingAuth::url`].
    fn begin_auth(&self) -> Result<PendingAuth, SyncError>;
    /// Exchanges the authorized request token for the user's credentials.
    fn finish_auth(&self, pending: &PendingAuth) -> Result<Credentials, SyncError>;
    fn find_remote_id(
        &self,
        credentials: &Credentials,
        isbn: &str,
    ) -> Result<Option<String>, SyncError>;
    /// The work of each of `book_ids` that the service knows, by book id. All editions of one
    /// book share their work (`docs/library/sync-services.md`, "The work of a book"). A book id that
    /// the service does not know has no entry.
    fn work_ids(
        &self,
        credentials: &Credentials,
        book_ids: &[String],
    ) -> Result<HashMap<String, String>, SyncError>;
    /// Reads every book on every shelf of the user.
    fn fetch_library(&self, credentials: &Credentials) -> Result<Vec<RemoteBook>, SyncError>;
    /// The account of `credentials`: the copy of the shelves of one account is no copy of
    /// another ([`RemoteCopy::account`]), and the base of a sync with one account is no base of
    /// a sync with another (`ryn_store::ServiceBase`).
    fn account(&self, _credentials: &Credentials) -> Result<String, SyncError> {
        Ok(String::new())
    }
    /// Each shelf of the user with the number of books on it. `None` if the service gives no
    /// such list: then each read of the shelves reads the whole list ([`read_library`]).
    fn shelf_counts(
        &self,
        _credentials: &Credentials,
    ) -> Result<Option<Vec<ShelfCount>>, SyncError> {
        Ok(None)
    }
    /// The books whose last change is at `since` or later: at least each of them, newest
    /// first. [`read_library`] calls it only if [`SyncService::shelf_counts`] gives counts.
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
    /// Each book on the shelf `shelf`: the shelf of a status, or a shelf that is not
    /// exclusive.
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
    /// Sends only what differs between `remote` (the current remote state, None if the book is on no shelf) and `local`.
    fn push(
        &self,
        credentials: &Credentials,
        remote_id: &str,
        remote: Option<&RemoteBook>,
        local: &BookState,
    ) -> Result<(), SyncError>;
    /// Sends the progress of a book, in percent. The service posts it in the feed of the
    /// user (`docs/library/sync-services.md`, "Progress").
    fn send_progress(
        &self,
        credentials: &Credentials,
        remote_id: &str,
        percent: u8,
    ) -> Result<(), SyncError>;
}

/// Midnight UTC of the day of `at`.
fn day(at: Timestamp) -> Timestamp {
    const DAY: i64 = 86_400_000;
    Timestamp(at.0.div_euclid(DAY) * DAY)
}

/// True if two optional timestamps fall on different UTC dates. Services store dates
/// such as "date read" with a precision of one day.
pub(crate) fn dates_differ(a: Option<Timestamp>, b: Option<Timestamp>) -> bool {
    a.map(Timestamp::date_string) != b.map(Timestamp::date_string)
}

// fuzz_api start
/// The parsers that the fuzz targets of `fuzz/` call (`docs/fuzzing.md`, "Fuzzing"). Not an API.
#[doc(hidden)]
pub mod fuzz_api {
    pub use crate::goodreads::parse_goodreads_date;
    pub use crate::xml::parse as xml_parse;
}
// fuzz_api end

#[cfg(test)]
#[path = "lib_future_times_tests.rs"]
mod future_times_tests;
