//! Synthetic test fixtures. None of this data comes from a real library.

pub mod books;
pub mod calibre;
pub mod claims;
pub mod kindle;
pub mod kobo;
pub mod kobo_layouts;
pub mod mtp;
pub mod narration;
pub mod protection;
pub mod sqlite;
pub mod structure;

pub use books::{BookSpec, MobiCompression};

/// The options of each entry of a fixture zip. The zip crate names the system of the
/// computer that writes the file (DOS on Windows, Unix elsewhere); a fixture names Unix, so
/// that it has the same bytes on every system. The caches of the tests are keyed by these
/// bytes (`docs/platforms/windows.md`, "Builds").
pub fn zip_options() -> zip::write::SimpleFileOptions {
    zip::write::SimpleFileOptions::default().system(zip::System::Unix)
}
