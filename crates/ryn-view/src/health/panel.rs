use ryn_api::health::{AddChoice, Check, CheckFix};
use ryn_api::{BookId, LibraryId};

use super::{HealthState, MergeSheet, only_skips};
use crate::state::{ViewState, grouped};

#[derive(Debug, Clone, PartialEq)]
pub enum AddReviewStep {
    Nothing,
    Skipped {
        file: Option<LibraryId>,
    },
    File {
        library: LibraryId,
        choices: Vec<AddChoice>,
    },
    Books {
        library: LibraryId,
        choices: Vec<AddChoice>,
    },
}

impl HealthState {
    pub fn check_total(&self) -> Option<u32> {
        self.health
            .as_ref()
            .map(|h| h.checks.iter().map(|c| c.count).sum::<u32>())
    }

    pub fn unchecked(&self) -> u32 {
        self.health.as_ref().map_or(0, |h| h.unchecked)
    }

    pub fn check_count(&self, check: Check) -> String {
        let count = self.health.as_ref().map_or(0, |h| h.count(check));
        if count == 0 && check.reads_files() && self.unchecked() > 0 {
            "–".to_owned()
        } else {
            grouped(u64::from(count))
        }
    }

    pub fn skip_all(&mut self) -> Option<LibraryId> {
        self.end_review()
            .filter(|review| review.file)
            .map(|review| review.library)
    }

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
    pub fn files_note(&self) -> Option<String> {
        let left = self.health.unchecked();
        if left == 0 {
            return None;
        }
        let shown = grouped(u64::from(left));
        let connection = &self.server.connection;
        let reads_here = self.is_admin() && !connection.shows_another_mac();
        Some(if self.health.checking_files {
            ryn_text::text!("health-panel-reading-files", left = shown)
        } else if reads_here || connection.headless {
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

    pub fn skip_add_review(&mut self) -> Option<LibraryId> {
        self.health.skip_all()
    }

    pub fn add_review_step(&mut self) -> AddReviewStep {
        self.health.add_review_step()
    }
}

pub fn fix_label(fix: CheckFix) -> Option<&'static str> {
    match fix {
        CheckFix::FixCase => Some(ryn_text::text!("health-panel-fix-case")),
        CheckFix::OneName => Some(ryn_text::text!("health-panel-use-one-name")),
        CheckFix::MoveToSeries => Some(ryn_text::text!("health-panel-move-to-series")),
        CheckFix::EditDetails => None,
    }
}

pub fn spelling_count(books: u32) -> String {
    ryn_text::text!("health-panel-books", count = books)
}

impl MergeSheet {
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
