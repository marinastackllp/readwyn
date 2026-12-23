use std::path::PathBuf;

use ryn_api::health::{
    AddAction, AddMatch, Check, CheckCount, DuplicateBook, DuplicateGroup, LibraryHealth,
    MatchStrength,
};
use ryn_api::{AddReport, BookRow, Connection, Format, Level, LinkState, Target, Timestamp};

use super::super::AddReview;
use super::*;

fn row(id: u64, title: &str) -> BookRow {
    BookRow {
        id: BookId(id),
        title: title.into(),
        authors: vec!["Jane Austen".into()],
        series: None,
        status: None,
        shelves: Vec::new(),
        rating: None,
        percent_read: None,
        last_read: None,
        date_added: Timestamp(0),
        languages: Vec::new(),
        formats: vec![Format::Epub],
        readable: true,
        cover_path: None,
        thumb_path: None,
        highlights: 0,
        notes: 0,
        reviewed: false,
        series_group: None,
    }
}

fn health(unchecked: u32) -> LibraryHealth {
    LibraryHealth {
        checks: vec![
            CheckCount {
                check: Check::ALL[0],
                count: 3,
                ignored: 1,
            },
            CheckCount {
                check: Check::ALL[1],
                count: 4,
                ignored: 0,
            },
        ],
        unchecked,
        ..LibraryHealth::default()
    }
}

fn merge_sheet(books: u64) -> MergeSheet {
    MergeSheet {
        group: DuplicateGroup {
            strength: MatchStrength::SameEdition,
            reason: "ISBN".into(),
            books: (1..=books)
                .map(|id| DuplicateBook {
                    row: row(id, &format!("Book {id}")),
                    size: 0,
                })
                .collect(),
        },
        keep: BookId(1),
        plan: None,
        files: Vec::new(),
    }
}

fn review(can_add_to: bool, library: &LibraryId, file: bool) -> AddReview {
    AddReview::new(
        vec![AddMatch {
            path: PathBuf::from("/in/Persuasion.epub"),
            title: "Persuasion".into(),
            authors: vec!["Jane Austen".into()],
            format: Format::Epub,
            book: row(4, "Persuasion"),
            strength: MatchStrength::SameEdition,
            can_add_to,
        }],
        0,
        library.clone(),
        file,
    )
}

#[test]
fn the_checks_count_the_findings_of_every_check() {
    let mut state = HealthState::default();
    assert_eq!(state.check_total(), None);
    state.health = Some(health(0));
    assert_eq!(state.check_total(), Some(7));
}

/// The library of another Mac, which reads the files when its own panel shows.
fn another_mac(level: Level, headless: bool) -> Connection {
    Connection {
        target: Target::AnotherMac {
            address: "192.168.1.20:7313".into(),
        },
        state: LinkState::Connected,
        level: Some(level),
        headless,
        ..Connection::this_mac("Sid’s iMac")
    }
}

fn shows(unchecked: u32) -> crate::state::ViewState {
    let mut state = crate::state::ViewState::default();
    state.health.health = Some(health(unchecked));
    state
}

#[test]
fn the_reading_note_counts_the_files_left_while_this_mac_reads_them() {
    let mut state = shows(1204);
    let reading = Some("Reading the files of the library: 1,204 left.");
    // This Mac holds the library: it reads the files while the panel shows.
    assert_eq!(state.files_note().as_deref(), reading);
    state.health.checking_files = true;
    assert_eq!(state.files_note().as_deref(), reading);
    state.health.health = Some(health(0));
    assert_eq!(state.files_note(), None);
}

/// A user at the level Read, or any user of the library of another Mac, sees the files that
/// are not read too: the checks of files leave them out (`HealthChecksNotRead.dc.html`).
#[test]
fn every_user_of_another_mac_sees_the_files_that_are_not_read() {
    for level in [Level::Reading, Level::Guest, Level::Admin] {
        let mut state = shows(1204);
        state.server.connection = another_mac(level, false);
        assert_eq!(
            state.files_note().as_deref(),
            Some(
                "1,204 files are not read yet. The checks leave them out until this panel \
                 opens on Sid’s iMac."
            ),
            "{level:?}"
        );
        state.health.health = Some(health(1));
        assert_eq!(
            state.files_note().as_deref(),
            Some(
                "1 file is not read yet. The checks leave it out until this panel opens on Sid’s iMac."
            ),
            "{level:?}"
        );
        state.health.health = Some(health(0));
        assert_eq!(state.files_note(), None, "{level:?}");
    }
}

/// `ryn-server` has no panel: the note names no place to open it.
#[test]
fn the_note_of_a_server_without_the_app_names_no_panel() {
    let mut state = shows(66);
    state.server.connection = another_mac(Level::Reading, true);
    assert_eq!(
        state.files_note().as_deref(),
        Some("66 files are not read yet. The checks leave them out.")
    );
}

#[test]
fn the_note_waits_for_the_panel() {
    let state = crate::state::ViewState::default();
    assert_eq!(state.health.unchecked(), 0);
    assert_eq!(state.files_note(), None);
}

/// Beside a check that reads the files, 0 shows as "–" while files are not read: a count of
/// 0 never stands for "not checked". Another check, or a check with findings, shows its
/// count.
#[test]
fn a_check_of_files_shows_no_zero_while_files_are_not_read() {
    let counts = |unchecked: u32| LibraryHealth {
        checks: vec![
            CheckCount {
                check: Check::SmallCover,
                count: 1204,
                ignored: 0,
            },
            CheckCount {
                check: Check::BrokenEpub,
                count: 0,
                ignored: 0,
            },
            CheckCount {
                check: Check::Drm,
                count: 0,
                ignored: 0,
            },
            CheckCount {
                check: Check::DidNotConvert,
                count: 0,
                ignored: 0,
            },
        ],
        unchecked,
        ..LibraryHealth::default()
    };
    let mut state = HealthState {
        health: Some(counts(66)),
        ..HealthState::default()
    };
    assert_eq!(state.check_count(Check::BrokenEpub), "–");
    assert_eq!(state.check_count(Check::Drm), "–");
    assert_eq!(state.check_count(Check::SmallCover), "1,204");
    assert_eq!(state.check_count(Check::DidNotConvert), "0");
    assert_eq!(state.check_count(Check::Case), "0");
    state.health = Some(counts(0));
    assert_eq!(state.check_count(Check::BrokenEpub), "0");
    assert_eq!(state.check_count(Check::Drm), "0");
    assert_eq!(HealthState::default().check_count(Check::BrokenEpub), "0");
}

#[test]
fn each_fix_of_a_finding_has_its_label() {
    assert_eq!(fix_label(CheckFix::FixCase), Some("Fix case…"));
    assert_eq!(fix_label(CheckFix::OneName), Some("Use one name…"));
    assert_eq!(fix_label(CheckFix::MoveToSeries), Some("Move to series…"));
    assert_eq!(fix_label(CheckFix::EditDetails), None);
}

#[test]
fn a_spelling_counts_its_books() {
    assert_eq!(spelling_count(1), "1 book");
    assert_eq!(spelling_count(0), "0 books");
    assert_eq!(spelling_count(1204), "1204 books");
}

#[test]
fn a_file_of_a_merge_names_the_book_that_it_comes_from() {
    let two = merge_sheet(2);
    assert_eq!(two.file_source(BookId(1)), "From the kept book");
    assert_eq!(two.file_source(BookId(2)), "From the other book");
    assert_eq!(two.single_file_note(BookId(1)), "· the kept book has it");
    assert_eq!(
        two.single_file_note(BookId(2)),
        "· comes from the other book"
    );
    let three = merge_sheet(3);
    assert_eq!(three.file_source(BookId(3)), "From “Book 3”");
    assert_eq!(three.file_source(BookId(9)), "From “”");
    assert_eq!(
        three.single_file_note(BookId(3)),
        "· comes from another book"
    );
}

#[test]
fn skip_all_closes_the_review_and_ends_the_review_of_a_file() {
    let home = LibraryId("home".into());
    let mut state = HealthState {
        review: Some(review(true, &home, true)),
        ..HealthState::default()
    };
    assert_eq!(state.skip_all(), Some(home.clone()));
    assert_eq!(state.review, None);
    assert_eq!(state.skip_all(), None);
    state.review = Some(review(true, &home, false));
    assert_eq!(state.skip_all(), None);
    assert_eq!(state.review, None);
}

#[test]
fn add_sends_the_choices_to_the_library_of_the_add_of_the_review() {
    let home = LibraryId("home".into());
    let other = LibraryId("other".into());
    let choices = review(true, &home, false).choices();
    let mut state = HealthState::default();
    // Without a review, nothing happens.
    assert_eq!(state.add_review_step(), AddReviewStep::Nothing);
    state.review = Some(review(true, &home, false));
    assert_eq!(
        state.add_review_step(),
        AddReviewStep::Books {
            library: home.clone(),
            choices: choices.clone()
        }
    );
    assert_eq!(state.review, None);
    state.review = Some(review(true, &other, true));
    assert_eq!(
        state.add_review_step(),
        AddReviewStep::File {
            library: other.clone(),
            choices
        }
    );
    // Every choice is a skip.
    state.review = Some(review(false, &other, true));
    assert_eq!(
        state.review.as_ref().map(|r| r.actions.clone()),
        Some(vec![AddAction::Skip])
    );
    assert_eq!(
        state.add_review_step(),
        AddReviewStep::Skipped { file: Some(other) }
    );
    state.review = Some(review(false, &home, false));
    assert_eq!(
        state.add_review_step(),
        AddReviewStep::Skipped { file: None }
    );
}

#[test]
fn a_review_that_ends_while_another_shows_waits_for_it() {
    let home = LibraryId("home".into());
    let other = LibraryId("other".into());
    let report = AddReport {
        review: review(true, &home, false).matches,
        ..AddReport::default()
    };
    let mut state = HealthState::default();
    assert!(state.open_add_review(&report, other.clone(), true));
    assert!(!state.open_add_review(&report, home.clone(), false));
    assert_eq!(state.review.as_ref().map(|r| r.file), Some(true));
    assert!(matches!(
        state.add_review_step(),
        AddReviewStep::File { library, .. } if library == other
    ));
    // The waiting review shows next, and keeps its own library.
    assert_eq!(state.review.as_ref().map(|r| r.file), Some(false));
    assert!(matches!(
        state.add_review_step(),
        AddReviewStep::Books { library, .. } if library == home
    ));
    assert_eq!(state.review, None);
}

#[test]
fn the_end_of_the_reader_ends_only_the_reviews_of_its_file() {
    let home = LibraryId("home".into());
    let mut state = HealthState {
        review: Some(review(true, &home, true)),
        waiting_reviews: vec![
            review(true, &home, false),
            review(true, &home, true),
            review(false, &home, false),
        ],
        ..HealthState::default()
    };
    state.end_file_reviews();
    assert_eq!(state.review, Some(review(true, &home, false)));
    assert_eq!(state.waiting_reviews, vec![review(false, &home, false)]);
    state.end_file_reviews();
    assert_eq!(state.review, Some(review(true, &home, false)));
}

#[test]
fn skip_all_of_the_window_ends_the_review_of_a_file_of_the_reader() {
    let home = LibraryId("home".into());
    let mut state = crate::state::ViewState::default();
    state.health.review = Some(review(true, &home, true));
    assert_eq!(state.skip_add_review(), Some(home));
    assert_eq!(state.health.review, None);
    assert_eq!(state.skip_add_review(), None);
}

#[test]
fn add_of_the_window_uses_the_library_of_the_review_not_the_current_library() {
    let home = LibraryId("home".into());
    let other = LibraryId("other".into());
    let choices = review(true, &home, false).choices();
    let mut state = crate::state::ViewState::default();
    state.library.current = Some(home.clone());
    state.health.review = Some(review(true, &other, true));
    assert_eq!(
        state.add_review_step(),
        AddReviewStep::File {
            library: other.clone(),
            choices: choices.clone()
        }
    );
    assert_eq!(state.health.review, None);
    state.health.review = Some(review(true, &other, false));
    assert_eq!(
        state.add_review_step(),
        AddReviewStep::Books {
            library: other,
            choices
        }
    );
}
