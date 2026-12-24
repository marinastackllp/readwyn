use super::*;
use crate::health::AddReviewStep;
use crate::import::{DeviceImportRequest, ImportSource};
use ryn_api::health::{AddAction, AddMatch, MatchStrength};
use ryn_api::{BookRow, DeviceImportReport, Format, Timestamp};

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

fn a_match(title: &str) -> AddMatch {
    AddMatch {
        path: PathBuf::from(format!("/Users/reader/Books/{title}.epub")),
        title: title.into(),
        authors: vec!["Jane Austen".into()],
        format: Format::Epub,
        book: row(7, title, vec![Format::Pdf]),
        strength: MatchStrength::SameText,
        can_add_to: true,
    }
}

#[test]
fn the_toast_of_an_add_to_another_library_counts_the_files_that_were_not_added() {
    let mut state = ViewState::default();
    state.library.libraries = ["Home", "Work"]
        .map(|name| LibraryInfo {
            id: LibraryId(name.to_lowercase()),
            name: name.into(),
            data_folder: PathBuf::new(),
        })
        .into();
    state.select_library(LibraryId("work".into()));
    let report = AddReport {
        added: vec![BookId(1)],
        review: vec![a_match("Persuasion"), a_match("Emma")],
        ..AddReport::default()
    };

    state.apply_add_report(&report, &LibraryId("home".into()), 0, false);

    assert_eq!(
        state.notices.message.as_deref(),
        Some("Added 1 book to Home. 2 files look like books you have, so they were not added.")
    );
    assert!(!state.notices.is_error);
}

#[test]
fn the_notice_of_an_e_reader_import_to_another_library_counts_the_files_that_were_not_added() {
    let mut state = ViewState::default();
    let home = LibraryId("home".into());
    state.select_library(LibraryId("work".into()));
    let asked = DeviceImportRequest {
        library: home.clone(),
        source: ImportSource {
            mount: PathBuf::from("/x/reader"),
            name: "Reader".into(),
        },
        keys: Vec::new(),
    };
    let report = DeviceImportReport {
        report: AddReport {
            added: vec![BookId(1)],
            review: vec![a_match("Persuasion")],
            ..AddReport::default()
        },
        total: 2,
        ..DeviceImportReport::default()
    };

    state.apply_device_import(&asked, &report);

    state.select_library(home);
    assert_eq!(
        state.import_done().unwrap().problems.as_deref(),
        Some("1 file looks like a book you have, so it was not added.")
    );
}

#[test]
fn the_review_of_an_add_goes_to_the_library_of_the_add() {
    let home = LibraryId("home".into());
    let work = LibraryId("work".into());
    let mut state = ViewState::default();
    state.select_library(home.clone());

    state.select_library(work.clone());

    let report = AddReport {
        review: vec![a_match("Persuasion")],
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
