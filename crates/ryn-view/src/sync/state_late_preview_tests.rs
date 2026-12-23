//! A preview that comes after the user went on never changes the review that shows: it does
//! not turn the tabs, it does not open a review that Cancel or Apply closed, and only the
//! last review that the user asked for on the Sync screen opens.

use std::path::PathBuf;

use super::*;

fn library() -> LibraryId {
    LibraryId("main".to_owned())
}

fn device() -> PathBuf {
    PathBuf::from("/Volumes/A")
}

fn reply(id: u64, direction: SyncDirection) -> SyncPreviewReply {
    SyncPreviewReply {
        preview: SyncPreview {
            id,
            direction,
            device_name: "Clara".into(),
            rows: Vec::new(),
            notes: Vec::new(),
            left_out: Vec::new(),
            left_out_rows: Vec::new(),
            unread_highlights: Vec::new(),
            notice: None,
        },
        rows: Vec::new(),
        options: DeviceOptions::default(),
    }
}

/// The click on a direction of the Sync screen.
fn ask(state: &mut ViewState, direction: SyncDirection) -> SyncPreviewRequest {
    state
        .sync
        .preview_request(Some(library()), device(), direction, None)
        .expect("a library shows")
}

/// The review of Device → Readwyn (preview 1) is open.
fn open_review() -> ViewState {
    let mut state = ViewState::default();
    state.library.current = Some(library());
    let asked = ask(&mut state, SyncDirection::FromDevice);
    state.apply_sync_preview(&asked, reply(1, SyncDirection::FromDevice));
    assert_eq!(shown(&state), Some((1, SyncDirection::FromDevice)));
    state
}

/// The first click on the other tab: the request of its read.
fn turn_to_device(state: &mut ViewState) -> SyncPreviewRequest {
    let asked = state
        .sync
        .direction_preview_request(Some(library()), SyncDirection::ToDevice)
        .expect("the direction never showed");
    assert!(state.sync.turn_before_read(SyncDirection::ToDevice));
    asked
}

fn keep_finished(state: &ViewState) -> SyncPreviewRequest {
    state
        .sync
        .keep_finished_preview_request(Some(library()))
        .expect("the review is open")
}

/// The preview of the lines that show, and the direction of the tabs.
fn shown(state: &ViewState) -> Option<(u64, SyncDirection)> {
    let dialog = state.sync.dialog.as_ref()?;
    Some((dialog.preview.id, dialog.tab_direction()))
}

#[test]
fn the_reply_of_a_tab_that_the_user_left_does_not_turn_the_review() {
    let mut state = open_review();
    let asked = turn_to_device(&mut state);
    assert!(state.sync.turn_to_kept(SyncDirection::FromDevice));
    state.apply_sync_preview(&asked, reply(2, SyncDirection::ToDevice));
    assert_eq!(
        shown(&state),
        Some((1, SyncDirection::FromDevice)),
        "the user went back to Device → Readwyn"
    );

    // The device was read for the other tab: its lines show without a second read.
    assert!(state.sync.turn_to_kept(SyncDirection::ToDevice));
    assert!(state.sync.finish_turn());
    assert_eq!(shown(&state), Some((2, SyncDirection::ToDevice)));
}

#[test]
fn the_reply_of_keep_finished_books_does_not_turn_the_tabs_back() {
    // To a tab that waits for its read.
    let mut state = open_review();
    let keep = keep_finished(&state);
    let turn = turn_to_device(&mut state);
    state.apply_sync_preview(&keep, reply(2, SyncDirection::FromDevice));
    assert_eq!(shown(&state), Some((2, SyncDirection::ToDevice)));
    state.apply_sync_preview(&turn, reply(3, SyncDirection::ToDevice));
    assert_eq!(shown(&state), Some((3, SyncDirection::ToDevice)));

    // To a tab whose lines the review kept.
    let keep = keep_finished(&state);
    assert!(state.sync.turn_to_kept(SyncDirection::FromDevice));
    assert!(state.sync.finish_turn());
    state.apply_sync_preview(&keep, reply(4, SyncDirection::ToDevice));
    assert_eq!(shown(&state), Some((2, SyncDirection::FromDevice)));
    // The new preview took the place of the kept one: the backend knows only the new one.
    assert!(state.sync.show_kept_direction(SyncDirection::ToDevice));
    assert_eq!(shown(&state), Some((4, SyncDirection::ToDevice)));
}

#[test]
fn a_reply_after_cancel_opens_no_review() {
    let mut state = open_review();
    let keep = keep_finished(&state);
    let turn = turn_to_device(&mut state);
    assert!(state.sync.close_review().is_some());
    state.apply_sync_preview(&keep, reply(2, SyncDirection::FromDevice));
    assert_eq!(shown(&state), None, "the reply of \"Keep finished books\"");
    state.apply_sync_preview(&turn, reply(3, SyncDirection::ToDevice));
    assert_eq!(shown(&state), None, "the reply of the other tab");

    // The next click on the Sync screen opens its review.
    let asked = ask(&mut state, SyncDirection::ToDevice);
    state.apply_sync_preview(&asked, reply(4, SyncDirection::ToDevice));
    assert_eq!(shown(&state), Some((4, SyncDirection::ToDevice)));
}

#[test]
fn a_reply_after_apply_opens_no_review() {
    let mut state = open_review();
    let keep = keep_finished(&state);
    assert!(state.sync.apply_sync_request(Some(library())).is_some());
    state.apply_sync_preview(&keep, reply(2, SyncDirection::FromDevice));
    assert_eq!(shown(&state), None);
}

#[test]
fn the_last_direction_that_the_user_asked_for_on_the_sync_screen_opens() {
    let mut state = ViewState::default();
    state.library.current = Some(library());
    let from = ask(&mut state, SyncDirection::FromDevice);
    let to = ask(&mut state, SyncDirection::ToDevice);
    state.apply_sync_preview(&to, reply(2, SyncDirection::ToDevice));
    state.apply_sync_preview(&from, reply(1, SyncDirection::FromDevice));
    assert_eq!(shown(&state), Some((2, SyncDirection::ToDevice)));
}
