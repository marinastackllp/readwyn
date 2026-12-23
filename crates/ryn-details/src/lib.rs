//! The details and the covers of a book that the user edits or that the metadata sources find: the
//! edit of details, "Fetch details", "Find better covers", and "Fetch missing details".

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

#[derive(Default)]
pub struct DetailsFields {
    pub(crate) found_covers: better_covers::Runs,
    pub(crate) found_details: found_details::Runs,
}

pub trait DetailsHost: Host {
    fn details_fields(&self) -> &DetailsFields;
    fn metadata_sources(&self) -> &[Arc<dyn ryn_metadata::MetadataSource>];
    fn source_name(&self, id: &str) -> String;
    fn add_job(&self, kind: JobKind, library: &LibraryId, total: u32) -> ApiResult<Arc<Slot>>;
    fn all_jobs(&self) -> Vec<Job>;
    fn book(&self, library: &LibraryId, book: BookId) -> ApiResult<BookDetail>;
    fn detail_reader(&self) -> fn(&Store, BookId) -> ApiResult<BookDetail>;
}

impl dyn DetailsHost + '_ {
    fn with_store<T>(
        &self,
        library: &LibraryId,
        f: impl FnOnce(&mut Store) -> ApiResult<T>,
    ) -> ApiResult<T> {
        ryn_host::with_store(self, library, f)
    }
}
