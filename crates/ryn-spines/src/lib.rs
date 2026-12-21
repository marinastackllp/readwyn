//! The books of the 3D library as a library keeps them: their list with the genre and the spine
//! colour of each book, their spine images, and the cover of a book that the user takes out.
//!
//! `ryn-core` keeps the state of this crate in one field of `Core` ([`SpinesFields`]), and gives
//! it to this crate through [`SpinesHost`] (`crates/ryn-core/src/hosts/spines.rs`). `ryn-library3d`
//! holds the rules of the 3D library; this crate reads the store and the files of a library
//! for them.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

mod colors;
pub mod library3d;
pub mod spines;

use std::collections::HashMap;

use parking_lot::Mutex;
use ryn_covers as covers;
use ryn_host::store::store_error;
use ryn_host::{Host, blobs, config, with_store};

/// The most threads of one call of this crate: the spine images that the core makes at the
/// same time (`spines::library_3d_spines`), and the covers whose spine colour it samples at
/// the same time (`colors::spine_colors`).
pub(crate) const MAX_THREADS: usize = 4;

/// The state of the spines. `Core` holds it as one field.
#[derive(Default)]
pub struct SpinesFields {
    /// Whether each book file has a spine image, by its content hash
    /// (`BookDetail::file_spine`).
    pub(crate) file_spines: Mutex<HashMap<String, bool>>,
}

/// The handles of this crate beyond [`Host`]: the state of the spines, which `Core` holds.
/// `ryn-core` implements it for `Core`.
pub trait SpinesHost: Host {
    /// The state of the spines, which `Core` holds.
    fn spines_fields(&self) -> &SpinesFields;
}
