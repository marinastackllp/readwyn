use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::{BookId, JobId};

#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CoverOrigin {
    #[default]
    Chosen,
    BookFile,
    Fetched(String),
}

impl CoverOrigin {
    pub fn is_chosen(&self) -> bool {
        *self == CoverOrigin::Chosen
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CoverSize {
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoverChange {
    pub book: BookId,
    pub title: String,
    pub authors: Vec<String>,
    pub current: Option<PathBuf>,
    pub current_size: Option<CoverSize>,
    pub found: PathBuf,
    pub found_size: CoverSize,
    pub source: String,
    pub source_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CoverKept {
    Chosen,
    NoTaller,
    NotFound,
    Failed(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeptCover {
    pub book: BookId,
    pub title: String,
    pub reason: CoverKept,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FoundCovers {
    pub job: Option<JobId>,
    pub books: u32,
    pub changes: Vec<CoverChange>,
    pub kept: Vec<KeptCover>,
}

impl CoverSize {
    pub fn is_shorter_than(self, other: CoverSize) -> bool {
        self.height < other.height
    }
}

impl FoundCovers {
    pub fn looked(&self) -> u64 {
        (self.changes.len() + self.kept.len()) as u64
    }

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
