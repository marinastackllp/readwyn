use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::{ApiError, BookId, Format, health};

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ConversionReport {
    pub converted: Vec<BookId>,
    pub failed: Vec<(BookId, String)>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct AddReport {
    pub added: Vec<BookId>,
    pub duplicates: Vec<(PathBuf, BookId)>,
    pub failed: Vec<(PathBuf, ApiError)>,
    #[serde(default)]
    pub skipped: Vec<(PathBuf, SkipReason)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub review: Vec<health::AddMatch>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub added_to: Vec<(PathBuf, BookId)>,
}

impl AddReport {
    pub fn append(&mut self, other: AddReport) {
        self.added.extend(other.added);
        self.duplicates.extend(other.duplicates);
        self.failed.extend(other.failed);
        self.skipped.extend(other.skipped);
        self.review.extend(other.review);
        self.added_to.extend(other.added_to);
    }

    pub fn dropped_books(&self) -> Vec<BookId> {
        let mut books: Vec<BookId> = Vec::new();
        let all = self
            .added
            .iter()
            .copied()
            .chain(self.duplicates.iter().map(|(_, book)| *book));
        for book in all {
            if !books.contains(&book) {
                books.push(book);
            }
        }
        books
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct AddProgress {
    pub done: u32,
    pub total: u32,
    pub step: AddStep,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AddStep {
    #[default]
    Reading,
    Converting,
    Uploading,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SkipReason {
    NoPages,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileCheck {
    pub path: PathBuf,
    pub format: Option<Format>,
    pub folder: bool,
}

pub fn check_by_extension(files: &[PathBuf]) -> Vec<FileCheck> {
    files
        .iter()
        .map(|path| {
            let folder = path.is_dir();
            FileCheck {
                path: path.clone(),
                format: path
                    .extension()
                    .and_then(|e| e.to_str())
                    .and_then(Format::from_extension)
                    .filter(|_| !folder),
                folder,
            }
        })
        .collect()
}
