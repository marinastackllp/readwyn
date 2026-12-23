//! My Words, the order of the dictionaries, and their downloads; `ryn-dict` holds the dictionaries
//! and the lookup.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

use ryn_api::{ApiResult, LibraryId};
use ryn_covers::KnownThumbs;
use ryn_host::Host;
use ryn_store::Store;

use ryn_host::{config, downloads, fault_probe};

pub mod dictionaries;
pub mod words;

#[derive(Default)]
pub struct WordsFields {
    pub(crate) words: std::sync::Mutex<Option<Store>>,
    pub(crate) known_entries: words::KnownEntries,
    pub(crate) downloads: dictionaries::Downloads,
}

impl WordsFields {
    pub fn close(&self) {
        *self.words.lock().unwrap_or_else(|e| e.into_inner()) = None;
        self.words.clear_poison();
    }
}

pub trait WordsHost: Host {
    fn words_fields(&self) -> &WordsFields;
    fn known_thumbs(&self) -> &KnownThumbs;
    fn dictionaries(&self) -> &ryn_dict::Dictionaries;
}

impl dyn WordsHost + '_ {
    pub(crate) fn with_store<T>(
        &self,
        library: &LibraryId,
        f: impl FnOnce(&mut Store) -> ApiResult<T>,
    ) -> ApiResult<T> {
        ryn_host::with_store(self, library, f)
    }
}
