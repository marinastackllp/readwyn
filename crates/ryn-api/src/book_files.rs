//! Book files on their way into a library: what "Add books" reports, how it reads each
//! file, and what a conversion to EPUB 3 reports.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::{BookId, Format, health};

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ConversionReport {
    pub converted: Vec<BookId>,
    /// Books whose original could not be converted, and why. They keep the original only.
    pub failed: Vec<(BookId, String)>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct AddReport {
    pub added: Vec<BookId>,
    /// Files that were already in the library: a file with the content hash of a stored file is
    /// skipped ("already in the library").
    pub duplicates: Vec<(PathBuf, BookId)>,
    pub failed: Vec<(PathBuf, String)>,
    /// Files that "Add books" does not add, with a reason that is not an error: a comic
    /// archive without a page image.
    #[serde(default)]
    pub skipped: Vec<(PathBuf, SkipReason)>,
    /// Files that look like a book of the library ("Same edition", "Same text", or "Same
    /// book, other edition"). They are not added: the review asks the user
    /// ([`crate::calls::BookCalls::add_reviewed`]). The files of one add match each other
    /// too: a second copy in the same add waits for the review. A file without a match comes
    /// in.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub review: Vec<health::AddMatch>,
    /// Files that became another format of a book: "Add to that book" of the review.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub added_to: Vec<(PathBuf, BookId)>,
}

impl AddReport {
    /// Adds the files of `other`, the report of a later run, to this report.
    pub fn append(&mut self, other: AddReport) {
        self.added.extend(other.added);
        self.duplicates.extend(other.duplicates);
        self.failed.extend(other.failed);
        self.skipped.extend(other.skipped);
        self.review.extend(other.review);
        self.added_to.extend(other.added_to);
    }

    /// The dropped books: the added books, then the books that were already in the
    /// library. A file that failed has no book.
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

/// What "Add books" does now: the count and the meter of its toast
/// ([`crate::calls::BookCalls::add_progress`]). Two runs of "Add books" in one library at
/// the same time add up.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct AddProgress {
    /// The files that are done: added, already in the library, skipped, failed, or waiting
    /// for the review.
    pub done: u32,
    /// The files of the run.
    pub total: u32,
    /// What the run does with the file after the done files.
    pub step: AddStep,
}

/// The step of "Add books" for the current file ([`AddProgress::step`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AddStep {
    /// The file is read, checked, and stored.
    #[default]
    Reading,
    /// The file is converted to EPUB 3.
    Converting,
    /// The app sends the file to the server of another Mac, before the server adds it.
    Uploading,
}

/// Why "Add books" skips a file that is no error.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SkipReason {
    /// A comic archive without a page image. "Add books" puts it in `AddReport::skipped`,
    /// not in `failed`, and the toast says `import-no-pages`:
    /// "Skipped “NAME”: it has no page images."
    NoPages,
}

/// How "Add books" reads one file, checked before the file is added.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileCheck {
    pub path: PathBuf,
    /// The format that "Add books" reads the file as. `None` if "Add books" skips the
    /// file: a folder, or a file in no book format.
    pub format: Option<Format>,
    pub folder: bool,
}

/// How [`crate::calls::BookCalls::add_books`] reads each of `files` without a check of the
/// content: a file gets the format of its extension.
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
