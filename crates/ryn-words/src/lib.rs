//! My Words, the order of the dictionaries, and their downloads; `ryn-dict` holds the
//! dictionaries and the lookup.
//!
//! The crate holds the saved terms, the lookups in the order of the user, and the downloads of
//! the dictionaries.
//!
//! `ryn-core` keeps the state of this crate in one field of `Core` ([`WordsFields`]), and gives
//! it to this crate through [`WordsHost`] (`crates/ryn-core/src/hosts/words.rs`).

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

use ryn_api::{ApiResult, LibraryId};
use ryn_covers::KnownThumbs;
use ryn_host::Host;
use ryn_store::Store;

// The modules of `ryn-host` at the paths that the moved code and its doc comments name
// (`crate::config`, `crate::downloads`, `crate::fault_probe`), as in `ryn-core`.
use ryn_host::{config, downloads, fault_probe};

pub mod dictionaries;
pub mod words;

/// The state of My Words and of the downloads of the dictionaries. `Core` holds it as one
/// field.
#[derive(Default)]
pub struct WordsFields {
    /// The store of My Words, open after its first use.
    pub(crate) words: std::sync::Mutex<Option<Store>>,
    /// The entries of the terms of My Words that the Words view looked up.
    pub(crate) known_entries: words::KnownEntries,
    /// The downloads of dictionaries that go on or failed.
    pub(crate) downloads: dictionaries::Downloads,
}

impl WordsFields {
    /// Closes the store of My Words: the libraries close (`Core::close_all`). A store that a
    /// panic poisoned closes too, and the next call opens it again.
    pub fn close(&self) {
        *self.words.lock().unwrap_or_else(|e| e.into_inner()) = None;
        self.words.clear_poison();
    }
}

/// The handles of this crate beyond [`Host`]: the state of My Words and of the downloads of the
/// dictionaries, which `Core` holds, the thumbnails of the covers, and the dictionaries of
/// this computer. `ryn-core` implements it for `Core`.
pub trait WordsHost: Host {
    /// The state of My Words and of the downloads of the dictionaries, which `Core` holds.
    fn words_fields(&self) -> &WordsFields;
    /// The thumbnails of the covers that the core saw (`Core::known_thumbs`).
    fn known_thumbs(&self) -> &KnownThumbs;
    /// The dictionaries of this computer in the order of the code (`Services::dictionaries`).
    fn dictionaries(&self) -> &ryn_dict::Dictionaries;
}

impl dyn WordsHost + '_ {
    /// Runs `f` with the store of a library ([`ryn_host::with_store`]).
    pub(crate) fn with_store<T>(
        &self,
        library: &LibraryId,
        f: impl FnOnce(&mut Store) -> ApiResult<T>,
    ) -> ApiResult<T> {
        ryn_host::with_store(self, library, f)
    }
}
