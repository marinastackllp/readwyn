//! The reply of "Add books" into one library after a switch to another library: its
//! review never sends a book ID of the first library to the second.

use super::*;
use crate::health::AddReviewStep;
use ryn_api::health::{AddAction, AddMatch, MatchStrength};
use ryn_api::{BookRow, Format, Timestamp};

fn row(id: u64, title: &str, formats: Vec<Format>) -> BookRow {
    BookRow {
        id: BookId(id),
        title: title.into(),
        authors: vec!["Jane Austen".into()],
        series: None,
        status: None,
        shelves: vec![],
        rating: None,
        percent_read: None,
        last_read: None,
        date_added: Timestamp(0),
        languages: vec![],
        formats,
        readable: false,
        cover_path: None,
        thumb_path: None,
        highlights: 0,
        notes: 0,
        reviewed: false,
        series_group: None,
    }
}

#[test]
fn the_review_of_an_add_goes_to_the_library_of_the_add() {
    let home = LibraryId("home".into());
    let work = LibraryId("work".into());
    let mut state = ViewState::default();
    state.select_library(home.clone());

    // "Add books" into Home starts: `add_files_then` keeps Home for the call. While the
    // files are read, the user clicks the library Work in the sidebar.
    state.select_library(work.clone());

    // The reply of the add into Home comes: one file looks like book 7 of Home, a PDF of
    // "Persuasion" without an EPUB, so the review offers "Add to that book".
    let report = AddReport {
        review: vec![AddMatch {
            path: PathBuf::from("/Users/reader/Books/persuasion.epub"),
            title: "Persuasion".into(),
            authors: vec!["Jane Austen".into()],
            format: Format::Epub,
            book: row(7, "Persuasion", vec![Format::Pdf]),
            strength: MatchStrength::SameText,
            can_add_to: true,
        }],
        ..AddReport::default()
    };
    state.apply_add_report(&report, &home, 0, false);

    // The user presses "Add" with the choice that the review starts with.
    let step = state.add_review_step();
    if let AddReviewStep::Books { library, choices } = &step {
        assert_eq!(
            choices.first().map(|c| c.action),
            Some(AddAction::AddTo { book: BookId(7) })
        );
        assert_ne!(
            library, &work,
            "bug: the review of the files added to Home sends \"Add to that book\" with book 7 \
             of Home to the library Work: the EPUB of \"Persuasion\" joins book 7 of Work, \
             another book"
        );
    }
}
