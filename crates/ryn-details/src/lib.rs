//! The details and the covers of a book that the user edits or that the metadata sources find:
//! the edit of details, "Fetch details", "Find better covers", and "Fetch missing details".
//!
//! `ryn-core` keeps the state of this crate in one field of `Core` ([`DetailsFields`]), and gives
//! it to this crate through [`DetailsHost`] (`crates/ryn-core/src/hosts/details.rs`), with the
//! metadata sources, the names of the sources, and the job list. A run of "Find better covers" or
//! "Fetch missing details" is a job of that list ([`jobs`]).

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

pub mod better_covers;
pub mod details;
pub mod fetch_errors;
pub mod found_details;
pub mod jobs;

use std::sync::Arc;

use ryn_api::{ApiResult, BookDetail, BookId, Job, JobKind, LibraryId};
use ryn_covers as covers;
use ryn_host::Host;
use ryn_host::config;
use ryn_host::store::{StoreLock, append, lock_store, store_error};
use ryn_store::Store;

use jobs::Slot;

/// The state of the runs of "Find better covers" and of "Fetch missing details". `Core` holds
/// it as one field.
#[derive(Default)]
pub struct DetailsFields {
    /// The runs of "Find better covers".
    pub(crate) found_covers: better_covers::Runs,
    /// The runs of "Fetch missing details".
    pub(crate) found_details: found_details::Runs,
}

/// The handles of this crate beyond [`Host`]: the state of the runs, which `Core` holds, the
/// metadata sources, and the job list. `ryn-core` implements it for `Core`.
pub trait DetailsHost: Host {
    /// The state of the runs, which `Core` holds.
    fn details_fields(&self) -> &DetailsFields;
    /// The metadata sources of the app (`Services::metadata_sources`).
    fn metadata_sources(&self) -> &[Arc<dyn ryn_metadata::MetadataSource>];
    /// The name of a metadata source or a reading service, by its ID (`Core::source_name`).
    fn source_name(&self, id: &str) -> String;
    /// A new running job of `kind` on `library`, unless the library runs a job (`Jobs::add`).
    fn add_job(&self, kind: JobKind, library: &LibraryId, total: u32) -> ApiResult<Arc<Slot>>;
    /// The jobs since the core started (`Core::all_jobs`).
    fn all_jobs(&self) -> Vec<Job>;
    /// The detail of a book as the book screen shows it (`BookCalls::book`): "Fetch details"
    /// searches with its title, its authors, and its identifiers.
    fn book(&self, library: &LibraryId, book: BookId) -> ApiResult<BookDetail>;
    /// The detail of a book as [`Host::detail`] gives it, as a function without the host: the
    /// thread of a run reads the detail of each book (`Core::detail`).
    fn detail_reader(&self) -> fn(&Store, BookId) -> ApiResult<BookDetail>;
}

impl dyn DetailsHost + '_ {
    /// Runs `f` with the store of a library ([`ryn_host::with_store`]).
    fn with_store<T>(
        &self,
        library: &LibraryId,
        f: impl FnOnce(&mut Store) -> ApiResult<T>,
    ) -> ApiResult<T> {
        ryn_host::with_store(self, library, f)
    }
}
