//! The rules of the panel of Library health and of its sheets that a front end draws: the
//! counts of the toolbar and of the list of checks, the note of the files that are not read,
//! the labels of the fixes, the sources of the files of a merge, and the steps of the review
//! of "Add books".

use ryn_api::health::{AddChoice, Check, CheckFix};
use ryn_api::{BookId, LibraryId};

use super::{HealthState, MergeSheet, only_skips};
use crate::state::{ViewState, grouped};

/// What "Add" of the review of "Add books" does.
#[derive(Debug, Clone, PartialEq)]
pub enum AddReviewStep {
    /// No review: nothing happens.
    Nothing,
    /// Every choice is a skip: nothing is added. With `file`, the review of a file of the
    /// reader ends without a report.
    Skipped { file: Option<LibraryId> },
    /// The review of a file of the reader: the file goes to `library`.
    File {
        library: LibraryId,
        choices: Vec<AddChoice>,
    },
    /// The review of "Add books": the books go to `library`.
    Books {
        library: LibraryId,
        choices: Vec<AddChoice>,
    },
}

impl HealthState {
    /// The count of the section Checks: the sum of the counts of the checks.
    pub fn check_total(&self) -> Option<u32> {
        self.health
            .as_ref()
            .map(|h| h.checks.iter().map(|c| c.count).sum::<u32>())
    }

    /// The files that the file checks and the text fingerprint did not read yet: 0 before
    /// the panel loads.
    pub fn unchecked(&self) -> u32 {
        self.health.as_ref().map_or(0, |h| h.unchecked)
    }

    /// The count beside a check in the list of checks: the findings that show, "1,204". A check
    /// that reads the files ([`Check::reads_files`]) shows "–" for 0 while files are not read: a
    /// count of 0 never stands for "not checked". A check that reads no files, for example Did not
    /// convert, keeps 0. A check with findings shows its count: the files that are not read can add
    /// more.
    pub fn check_count(&self, check: Check) -> String {
        let count = self.health.as_ref().map_or(0, |h| h.count(check));
        if count == 0 && check.reads_files() && self.unchecked() > 0 {
            "–".to_owned()
        } else {
            grouped(u64::from(count))
        }
    }

    /// "Skip all" of the review: the review closes, and the next waiting review shows.
    /// Returns the library of the review of a file of the reader: that review ends without
    /// a report.
    pub fn skip_all(&mut self) -> Option<LibraryId> {
        self.end_review()
            .filter(|review| review.file)
            .map(|review| review.library)
    }

    /// "Add" of the review: the review closes, the next waiting review shows, and the step
    /// tells what the front end does. The choices go to the library of the add of the
    /// review, whatever library the window shows: the book IDs of the matches belong to it.
    pub fn add_review_step(&mut self) -> AddReviewStep {
        let Some(review) = self.end_review() else {
            return AddReviewStep::Nothing;
        };
        let choices = review.choices();
        let library = review.library;
        if only_skips(&choices) {
            return AddReviewStep::Skipped {
                file: review.file.then_some(library),
            };
        }
        if review.file {
            AddReviewStep::File { library, choices }
        } else {
            AddReviewStep::Books { library, choices }
        }
    }
}

impl ViewState {
    /// The note of the files that are not read yet, under the line of Duplicates and at the
    /// head of the list of checks. Every user sees it while files are not read. While this
    /// Mac reads them, or if this Mac holds the library and reads them when the panel
    /// shows: "Reading the files of the library: 1,204 left." (`HealthChecksReading.dc.html`).
    /// On the library of another Mac, at any level: "1,204 files are not read yet. …": the
    /// checks leave them out until this panel opens on the Mac that holds the library, with
    /// its name (`HealthChecksNotRead.dc.html`). A server without the app (`ryn-server`) has
    /// no panel and reads only the files that come in: its note names no Mac.
    pub fn files_note(&self) -> Option<String> {
        let left = self.health.unchecked();
        if left == 0 {
            return None;
        }
        let shown = grouped(u64::from(left));
        let connection = &self.server.connection;
        let reads_here = self.is_admin() && !connection.shows_another_mac();
        Some(if self.health.checking_files || reads_here {
            ryn_text::text!("health-panel-reading-files", left = shown)
        } else if connection.headless {
            // `ryn-server` has no panel: it reads only the files that come in.
            ryn_text::text!(
                "health-panel-files-not-read-headless",
                count = left,
                shown = shown
            )
        } else {
            ryn_text::text!(
                "health-panel-files-not-read",
                count = left,
                shown = shown,
                name = connection.name.as_str()
            )
        })
    }

    /// "Skip all" of the review: the review closes. Returns the library of the review of a
    /// file of the reader: it ends without a report.
    pub fn skip_add_review(&mut self) -> Option<LibraryId> {
        self.health.skip_all()
    }

    /// "Add" of the review: the review closes. The step tells what the front end does.
    pub fn add_review_step(&mut self) -> AddReviewStep {
        self.health.add_review_step()
    }
}

/// The label of the button of a fix of one finding. `None` for "Edit details": that fix
/// has the buttons of [`super::finding_edits`].
pub fn fix_label(fix: CheckFix) -> Option<&'static str> {
    match fix {
        CheckFix::FixCase => Some(ryn_text::text!("health-panel-fix-case")),
        CheckFix::OneName => Some(ryn_text::text!("health-panel-use-one-name")),
        CheckFix::MoveToSeries => Some(ryn_text::text!("health-panel-move-to-series")),
        CheckFix::EditDetails => None,
    }
}

/// The number of books of a spelling of "Use one name": "1 book", "12 books".
pub fn spelling_count(books: u32) -> String {
    ryn_text::text!("health-panel-books", count = books)
}

impl MergeSheet {
    /// The source of a file of a format that two or more books have: the kept book, the
    /// title of another book in a group of three or more, or the other book.
    pub fn file_source(&self, book: BookId) -> String {
        if book == self.keep {
            ryn_text::text!("health-panel-from-the-kept-book").to_owned()
        } else if self.group.books.len() > 2 {
            let title = self
                .group
                .books
                .iter()
                .find(|b| b.row.id == book)
                .map(|b| b.row.title.clone())
                .unwrap_or_default();
            ryn_text::text!("health-panel-from-book", title = title)
        } else {
            ryn_text::text!("health-panel-from-the-other-book").to_owned()
        }
    }

    /// The note of a format that only one book has, after the name of the format.
    pub fn single_file_note(&self, book: BookId) -> &'static str {
        if book == self.keep {
            ryn_text::text!("health-panel-kept-book-has")
        } else if self.group.books.len() > 2 {
            ryn_text::text!("health-panel-comes-from-another-book")
        } else {
            ryn_text::text!("health-panel-comes-from-other-book")
        }
    }
}

#[cfg(test)]
#[path = "panel_tests.rs"]
mod tests;
