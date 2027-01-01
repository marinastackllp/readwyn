use std::path::PathBuf;

use ryn_api::health::{
    AddAction, AddMatch, Check, CheckCount, DuplicateBook, DuplicateGroup, LibraryHealth,
    MatchStrength,
};
use ryn_api::{AddReport, Connection, Format, Level, LinkState, Target};

use super::super::AddReview;
use super::super::tests::row;
use super::*;
use crate::state::Screen;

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
        progress: None,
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
fn the_checks_count_their_findings_and_the_sidebar_counts_the_duplicates_too() {
    let mut state = HealthState::default();
    assert_eq!((state.check_total(), state.total()), (None, None));
    state.health = Some(LibraryHealth {
        duplicate_count: 3,
        ..health(0)
    });
    assert_eq!(state.check_total(), Some(7));
    assert_eq!(state.total(), Some(10));
    state.health = Some(LibraryHealth::default());
    assert_eq!(state.check_total(), Some(0));
    assert_eq!(state.total(), None, "a library with nothing to fix");
}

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

fn shows(unchecked: u32) -> ViewState {
    let mut state = ViewState::default();
    state.health.health = Some(health(unchecked));
    state
}

#[test]
fn the_reading_note_counts_the_files_left_while_this_mac_reads_them() {
    assert_eq!(ViewState::default().files_note(), None, "no counts yet");
    let mut state = shows(1204);
    state.health.checking_files = true;
    let reading = Some("Reading the files of the library: 1,204 left.");
    assert_eq!(state.files_note().as_deref(), reading);
    state.health.health = Some(health(0));
    assert_eq!(state.files_note(), None);
}

#[test]
fn a_file_that_does_not_read_on_this_mac_shows_no_reading_note() {
    let library = ryn_api::LibraryId("books".into());
    let mut state = shows(1);
    state.library.current = Some(library.clone());
    state.screen = Screen::Health;
    state.health.begin_check_files();
    assert!(!state.apply_check_files(&library, 0));
    assert_eq!(
        state.files_note().as_deref(),
        Some("1 file is not read yet. The checks leave it out.")
    );
}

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
    assert_eq!(spelling_count(4), "4 books");
    assert_eq!(spelling_count(1), "1 book");
}

#[test]
fn a_file_of_a_merge_names_the_book_that_it_comes_from() {
    let two = merge_sheet(2);
    assert_eq!(two.book_source(BookId(1)), "From the kept book");
    assert_eq!(two.book_source(BookId(2)), "From the other book");
    assert_eq!(two.single_file_note(BookId(1)), "· the kept book has it");
    assert_eq!(
        two.single_file_note(BookId(2)),
        "· comes from the other book"
    );
    let three = merge_sheet(3);
    assert_eq!(three.book_source(BookId(3)), "From “Book 3”");
    assert_eq!(
        three.single_file_note(BookId(3)),
        "· comes from another book"
    );
}

#[test]
fn skip_all_closes_the_review_and_ends_the_review_of_a_file() {
    let home = LibraryId("home".into());
    let mut state = ViewState::default();
    state.health.review = Some(review(true, &home, true));
    assert_eq!(state.skip_add_review(), Some(home.clone()));
    assert_eq!(state.health.review, None);
    assert_eq!(state.skip_add_review(), None);
    state.health.review = Some(review(true, &home, false));
    assert_eq!(state.skip_add_review(), None, "a review of no reader file");
    assert_eq!(state.health.review, None);
}

#[test]
fn add_sends_the_choices_to_the_library_of_the_add_of_the_review() {
    let other = LibraryId("other".into());
    let choice = |action| ryn_api::health::AddChoice {
        path: PathBuf::from("/in/Persuasion.epub"),
        action,
    };
    let add = choice(AddAction::AddTo { book: BookId(4) });
    let mut state = ViewState::default();
    state.library.current = Some(LibraryId("home".into()));
    assert_eq!(state.add_review_step(), AddReviewStep::Nothing);

    state.health.review = Some(review(true, &other, false));
    assert_eq!(
        state.add_review_step(),
        AddReviewStep::Books {
            library: other.clone(),
            choices: vec![add.clone()],
        }
    );
    assert_eq!(state.health.review, None);

    let mut mixed = review(true, &other, true);
    mixed.matches.push(mixed.matches[0].clone());
    mixed.actions.push(AddAction::Skip);
    state.health.review = Some(mixed);
    assert_eq!(
        state.add_review_step(),
        AddReviewStep::File {
            library: other,
            choices: vec![add, choice(AddAction::Skip)],
        }
    );
}

#[test]
fn a_review_of_only_skips_adds_nothing() {
    let home = LibraryId("home".into());
    let mut state = ViewState::default();
    for (file, ends) in [(true, Some(home.clone())), (false, None)] {
        let skips = review(false, &home, file);
        assert_eq!(skips.actions, [AddAction::Skip]);
        state.health.review = Some(skips);
        assert_eq!(
            state.add_review_step(),
            AddReviewStep::Skipped { file: ends }
        );
        assert_eq!(state.health.review, None);
    }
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
fn a_library_that_goes_ends_its_reviews() {
    let home = LibraryId("home".into());
    let gone = LibraryId("gone".into());
    let mut state = ViewState::default();
    state.health.review = Some(review(true, &gone, false));
    state.health.waiting_reviews = vec![review(false, &gone, false), review(true, &home, false)];
    state.set_libraries(vec![ryn_api::LibraryInfo {
        id: home.clone(),
        name: "Home".into(),
        data_folder: PathBuf::new(),
    }]);
    assert_eq!(state.health.review, Some(review(true, &home, false)));
    assert_eq!(state.health.waiting_reviews, []);
}
