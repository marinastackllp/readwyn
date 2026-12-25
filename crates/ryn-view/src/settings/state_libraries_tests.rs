use std::path::PathBuf;

use super::*;

fn library(id: &str, name: &str) -> LibraryInfo {
    LibraryInfo {
        id: LibraryId(id.into()),
        name: name.into(),
        data_folder: PathBuf::from(format!("/libraries/{name}")),
    }
}

fn job(library: &str, kind: JobKind, state: JobState) -> Job {
    Job {
        id: ryn_api::JobId(1),
        kind,
        library: LibraryId(library.into()),
        state,
        done: 0,
        total: 0,
        percent: 40,
        current: None,
        step: None,
        seconds_left: None,
        message: None,
        warnings: Vec::new(),
        problem_books: 0,
        device: None,
    }
}

fn three() -> SettingsState {
    let mut state = SettingsState {
        libraries: vec![
            library("home", "Home library"),
            library("fiction", "Fiction archive"),
            library("kids", "Kids"),
        ],
        ..SettingsState::default()
    };
    state.stats.insert(
        LibraryId("kids".into()),
        LibraryStats {
            books: 58,
            size_bytes: 1_200_000_000,
            ..LibraryStats::default()
        },
    );
    state
}

fn ids(state: &SettingsState) -> Vec<&str> {
    state.libraries.iter().map(|l| l.id.0.as_str()).collect()
}

#[test]
fn delete_asks_first_and_names_the_books_and_the_size() {
    let state = three();
    let confirm = state.delete_library_confirm(&LibraryId("kids".into()));
    assert_eq!(
        confirm,
        Some(Confirm::DeleteLibrary {
            id: LibraryId("kids".into()),
            name: "Kids".into(),
            stats: state.stats.get(&LibraryId("kids".into())).cloned(),
        })
    );
    let (title, message, action) = confirm_text(
        &confirm.unwrap(),
        &Connection::default(),
        &OfflineBooks::default(),
    );
    assert_eq!(title, "Delete “Kids”?");
    assert_eq!(
        message,
        "Its 58 books go for good, with their highlights, notes, and progress, on every \
         device. This frees 1.2 GB. You can’t undo this."
    );
    assert_eq!(action, "Delete library");
}

#[test]
fn the_alert_of_a_library_without_books_says_so() {
    let mut state = three();
    let home = LibraryId("home".into());
    state.stats.insert(home.clone(), LibraryStats::default());
    let confirm = state.delete_library_confirm(&home).unwrap();
    let (title, message, _) =
        confirm_text(&confirm, &Connection::default(), &OfflineBooks::default());
    assert_eq!(title, "Delete “Home library”?");
    assert_eq!(message, "It has no books. You can’t undo this.");
    let one = Confirm::DeleteLibrary {
        id: LibraryId("one".into()),
        name: "One".into(),
        stats: Some(LibraryStats {
            books: 1,
            size_bytes: 900_000,
            ..LibraryStats::default()
        }),
    };
    let (_, message, _) = confirm_text(&one, &Connection::default(), &OfflineBooks::default());
    assert_eq!(
        message,
        "Its 1 book goes for good, with its highlights, notes, and progress, on every \
         device. This frees 0.9 MB. You can’t undo this."
    );
}

#[test]
fn the_alert_of_a_library_that_does_not_read_says_that_it_may_hold_books() {
    let mut state = three();
    let kids = LibraryId("kids".into());
    let mut texts = Vec::new();
    for unread in [Some("The disk is full."), None] {
        state.stats.remove(&kids);
        state.stats_unread = unread
            .map(|why| (kids.clone(), why.to_owned()))
            .into_iter()
            .collect();
        let confirm = state.delete_library_confirm(&kids).unwrap();
        texts.push(confirm_text(&confirm, &Connection::default(), &OfflineBooks::default()).1);
    }
    let text = "Readwyn can’t read this library. It may hold books, and they go for good on \
                every device. You can’t undo this.";
    assert_eq!(texts, [text, text]);
}

#[test]
fn a_confirmed_delete_calls_the_backend_and_reloads_every_window() {
    let mut state = three();
    state.confirm = state.delete_library_confirm(&LibraryId("kids".into()));
    assert_eq!(
        state.begin_confirmed(),
        Some(ConfirmRun::Call(ConfirmCall::DeleteLibrary(LibraryId(
            "kids".into()
        ))))
    );
    assert_eq!(
        Confirmed::LibraryDeleted.reload(),
        Reload {
            list: SettingsList::Libraries,
            publish: Some(SharedChange::Libraries),
        }
    );
}

#[test]
fn the_only_library_and_a_library_with_a_running_job_cannot_be_deleted() {
    let mut state = three();
    assert_eq!(state.delete_blocked(&LibraryId("kids".into())), None);
    state.jobs = vec![job("fiction", JobKind::Compact, JobState::Running)];
    assert_eq!(
        state.delete_blocked(&LibraryId("fiction".into())),
        Some(DeleteBlocked::RunsJob)
    );
    assert_eq!(
        state.delete_library_confirm(&LibraryId("fiction".into())),
        None
    );
    state.jobs = vec![job("fiction", JobKind::Import, JobState::Done)];
    assert_eq!(state.delete_blocked(&LibraryId("fiction".into())), None);
    state.libraries.truncate(1);
    assert_eq!(
        state.delete_blocked(&LibraryId("home".into())),
        Some(DeleteBlocked::OnlyLibrary)
    );
    assert_eq!(
        DeleteBlocked::OnlyLibrary.tooltip(),
        "The only library can’t be deleted. Create another library first."
    );
    assert_eq!(
        DeleteBlocked::RunsJob.tooltip(),
        "Wait until the job of this library ends."
    );
    assert_eq!(
        state.delete_library_confirm(&LibraryId("nope".into())),
        None
    );
}

#[test]
fn a_moved_library_takes_its_new_place_at_once() {
    let mut state = three();
    assert_eq!(
        state.begin_move_library(2, 0),
        Some(vec![
            LibraryId("kids".into()),
            LibraryId("home".into()),
            LibraryId("fiction".into()),
        ])
    );
    assert_eq!(ids(&state), ["kids", "home", "fiction"]);
    assert_eq!(state.begin_move_library(0, 1).unwrap().len(), 3);
    assert_eq!(ids(&state), ["home", "kids", "fiction"]);
    assert_eq!(state.begin_move_library(1, 1), None);
    assert_eq!(state.begin_move_library(0, 3), None);
    assert_eq!(state.begin_move_library(5, 0), None);
    assert_eq!(ids(&state), ["home", "kids", "fiction"]);
    assert_eq!(
        library_order_set(),
        Reload {
            list: SettingsList::Libraries,
            publish: Some(SharedChange::Libraries),
        }
    );
}

#[test]
fn the_grip_of_a_library_names_it() {
    assert_eq!(move_library_label("Kids"), "Move Kids");
}
