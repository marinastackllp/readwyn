//! Synthetic test fixtures.

pub mod books;
pub mod calibre;
pub mod claims;
pub mod comics;
pub mod huff;
pub mod kindle;
pub mod kobo;
pub mod kobo_layouts;
pub mod mtp;
pub mod narration;
pub mod protection;
pub mod sqlite;
pub mod structure;

pub use books::{BookSpec, MobiCompression};

/// The zip crate names the system that writes the file (DOS on Windows). The bytes must be the same
/// on every system, because they key the caches of the tests.
pub fn zip_options() -> zip::write::SimpleFileOptions {
    zip::write::SimpleFileOptions::default().system(zip::System::Unix)
}
