use std::path::PathBuf;

use super::*;

fn library(id: &str, name: &str) -> ryn_api::LibraryInfo {
    ryn_api::LibraryInfo {
        id: LibraryId(id.into()),
        name: name.into(),
        data_folder: PathBuf::new(),
    }
}

fn shows_work_after_a_review_of_home() -> ViewState {
    let mut state = ViewState::default();
    state.library.libraries = vec![library("home", "Home"), library("work", "Work")];
    state.select_library(LibraryId("home".into()));
    state.select_library(LibraryId("work".into()));
    state.library.query.filter.text = Some("tax".into());
    state.library.query.sort = ryn_api::SortKey::Title;
    state
}

fn message_of(report: AddReport) -> Option<String> {
    let mut state = shows_work_after_a_review_of_home();
    let query = state.library.query.clone();
    let applied = state.apply_add_review(&report, &LibraryId("home".into()));
    assert!(!applied.clear_search);
    assert!(applied.refresh);
    assert_eq!(state.library.query, query);
    assert_eq!(state.just_added(), None);
    state.notices.message
}

#[test]
fn a_review_that_ends_after_a_switch_only_names_its_library() {
    let joined = || vec![(PathBuf::from("/in/a.epub"), BookId(3))];
    assert_eq!(
        message_of(AddReport {
            added: vec![BookId(1)],
            ..AddReport::default()
        })
        .as_deref(),
        Some("Added 1 book to Home.")
    );
    assert_eq!(
        message_of(AddReport {
            added_to: joined(),
            ..AddReport::default()
        })
        .as_deref(),
        Some("Added 1 file to its book in Home.")
    );
    assert_eq!(
        message_of(AddReport {
            added: vec![BookId(1)],
            added_to: joined(),
            ..AddReport::default()
        })
        .as_deref(),
        Some("Added 1 book to Home. Added 1 file to its book.")
    );
}
