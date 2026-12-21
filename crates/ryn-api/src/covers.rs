//! High-resolution covers: where a cover comes from, and "Find better covers" on a
//! selection of books (`docs/features.md`, rows 5, 15, and 24, and "Metadata sources").

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::{BookId, JobId};

/// Where the cover of a book comes from. The record `cover_set` keeps it
/// (`docs/storage.md`). A fetch replaces only a cover that the user did not choose.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CoverOrigin {
    /// The user chose the cover: an image file or a pasted image.
    #[default]
    Chosen,
    /// The cover that the book file marks.
    BookFile,
    /// A metadata source gave the cover. The value is the ID of the source, for example
    /// `openlibrary`.
    Fetched(String),
}

impl CoverOrigin {
    /// True if the user chose the cover. A fetch never replaces it.
    pub fn is_chosen(&self) -> bool {
        *self == CoverOrigin::Chosen
    }
}

/// The size of a cover image in pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CoverSize {
    pub width: u32,
    pub height: u32,
}

/// One cover that "Find better covers" found: a taller cover for a book whose cover the
/// user did not choose. Nothing is stored until [`crate::calls::DetailCalls::apply_found_covers`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoverChange {
    pub book: BookId,
    pub title: String,
    pub authors: Vec<String>,
    /// The thumbnail of the current cover, or `None` if the book has no cover.
    pub current: Option<PathBuf>,
    pub current_size: Option<CoverSize>,
    /// The found cover, already scaled down to the cap. A file of the cache of the
    /// server.
    pub found: PathBuf,
    pub found_size: CoverSize,
    /// The ID of the source of the found cover, for example `openlibrary`.
    pub source: String,
    /// The name of the source, for example "Open Library".
    pub source_name: String,
}

/// Why "Find better covers" leaves the cover of a book as it is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CoverKept {
    /// The user chose the cover. The run sends no request for the book.
    Chosen,
    /// No source has a cover that is taller than the current cover.
    NoTaller,
    /// No source knows the book.
    NotFound,
    /// The sources did not answer. The value is the error.
    Failed(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeptCover {
    pub book: BookId,
    pub title: String,
    pub reason: CoverKept,
}

/// What a run of "Find better covers" found so far: the changes to review, and the books
/// whose cover stays. The run is a job ([`crate::JobKind::FindCovers`]).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FoundCovers {
    pub job: Option<JobId>,
    pub books: u32,
    /// The taller covers, in the order of the selection.
    pub changes: Vec<CoverChange>,
    /// The books whose cover stays, in the order of the selection.
    pub kept: Vec<KeptCover>,
}

impl CoverSize {
    pub fn is_shorter_than(self, other: CoverSize) -> bool {
        self.height < other.height
    }
}

impl FoundCovers {
    /// The books that the run looked at: all of the selection, or fewer after a stop.
    pub fn looked(&self) -> u64 {
        (self.changes.len() + self.kept.len()) as u64
    }

    /// The number of kept covers with `reason`, compared by kind.
    pub fn kept_count(&self, reason: &CoverKept) -> usize {
        self.kept
            .iter()
            .filter(|k| std::mem::discriminant(&k.reason) == std::mem::discriminant(reason))
            .count()
    }
}

#[cfg(test)]
#[path = "covers_tests.rs"]
mod tests;
