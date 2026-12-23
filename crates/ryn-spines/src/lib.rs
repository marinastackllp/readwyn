//! The books of the 3D library as a library keeps them: their list with the genre and the spine
//! colour of each book, their spine images, and the cover of a book that the user takes out.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

mod colors;
pub mod library3d;
pub mod spines;

use std::collections::HashMap;

use parking_lot::Mutex;
use ryn_covers as covers;
use ryn_host::store::store_error;
use ryn_host::{Host, blobs, config, with_store};

/// The most threads that one call makes spine images or samples covers on.
pub(crate) const MAX_THREADS: usize = 4;

#[derive(Default)]
pub struct SpinesFields {
    pub(crate) file_spines: Mutex<HashMap<String, bool>>,
}

pub trait SpinesHost: Host {
    fn spines_fields(&self) -> &SpinesFields;
}
