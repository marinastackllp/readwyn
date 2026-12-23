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

    state.select_library(work.clone());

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
