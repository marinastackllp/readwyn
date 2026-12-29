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
            placed_highlights: 0,
            notice: None,
        },
        rows: Vec::new(),
        options: DeviceOptions::default(),
    }
}

fn ask(state: &mut ViewState, direction: SyncDirection) -> SyncPreviewRequest {
    state
        .sync
        .preview_request(Some(library()), device(), direction, None)
        .expect("a library shows")
}

fn open_review() -> ViewState {
    let mut state = ViewState::default();
    state.library.current = Some(library());
    let asked = ask(&mut state, SyncDirection::FromDevice);
    state.apply_sync_preview(&asked, reply(1, SyncDirection::FromDevice));
    assert_eq!(shown(&state), Some((1, SyncDirection::FromDevice)));
    state
}

fn turn_to_device(state: &mut ViewState) -> SyncPreviewRequest {
    let asked = state
        .sync
        .direction_preview_request(Some(library()), SyncDirection::ToDevice)
        .expect("the direction never showed");
    assert!(state.sync.turn_before_read(SyncDirection::ToDevice));
    asked
}

fn keep_finished(state: &mut ViewState) -> SyncPreviewRequest {
    state
        .sync
        .keep_finished_preview_request(Some(library()))
        .expect("the review is open")
}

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

    assert!(state.sync.turn_to_kept(SyncDirection::ToDevice));
    assert!(state.sync.finish_turn());
    assert_eq!(shown(&state), Some((2, SyncDirection::ToDevice)));
}

#[test]
fn the_reply_of_keep_finished_books_does_not_turn_the_tabs_back() {
    let mut state = open_review();
    let keep = keep_finished(&mut state);
    let turn = turn_to_device(&mut state);
    state.apply_sync_preview(&keep, reply(2, SyncDirection::FromDevice));
    assert_eq!(shown(&state), Some((2, SyncDirection::ToDevice)));
    state.apply_sync_preview(&turn, reply(3, SyncDirection::ToDevice));
    assert_eq!(shown(&state), Some((3, SyncDirection::ToDevice)));

    let keep = keep_finished(&mut state);
    assert!(state.sync.turn_to_kept(SyncDirection::FromDevice));
    assert!(state.sync.finish_turn());
    state.apply_sync_preview(&keep, reply(4, SyncDirection::ToDevice));
    assert_eq!(shown(&state), Some((2, SyncDirection::FromDevice)));
    assert!(state.sync.show_kept_direction(SyncDirection::ToDevice));
    assert_eq!(shown(&state), Some((4, SyncDirection::ToDevice)));
}

#[test]
fn a_reply_after_cancel_opens_no_review() {
    let mut state = open_review();
    let keep = keep_finished(&mut state);
    let turn = turn_to_device(&mut state);
    assert!(state.sync.close_review().is_some());
    state.apply_sync_preview(&keep, reply(2, SyncDirection::FromDevice));
    assert_eq!(shown(&state), None, "the reply of \"Keep finished books\"");
    state.apply_sync_preview(&turn, reply(3, SyncDirection::ToDevice));
    assert_eq!(shown(&state), None, "the reply of the other tab");

    let asked = ask(&mut state, SyncDirection::ToDevice);
    state.apply_sync_preview(&asked, reply(4, SyncDirection::ToDevice));
    assert_eq!(shown(&state), Some((4, SyncDirection::ToDevice)));
}

#[test]
fn a_reply_after_apply_opens_no_review() {
    let mut state = open_review();
    let turn = turn_to_device(&mut state);
    assert!(state.sync.turn_to_kept(SyncDirection::FromDevice));
    assert!(state.sync.apply_sync_request(Some(library())).is_some());
    state.apply_sync_preview(&turn, reply(2, SyncDirection::ToDevice));
    assert_eq!(shown(&state), None);
}

#[test]
fn the_last_direction_that_the_user_asked_for_on_the_sync_screen_opens() {
    let mut state = ViewState::default();
    state.library.current = Some(library());
    let from = ask(&mut state, SyncDirection::FromDevice);
    let to = ask(&mut state, SyncDirection::ToDevice);
    state.apply_sync_preview(&from, reply(1, SyncDirection::FromDevice));
    assert_eq!(
        shown(&state),
        None,
        "the user asked for the other direction"
    );
    state.apply_sync_preview(&to, reply(2, SyncDirection::ToDevice));
    state.apply_sync_preview(&from, reply(1, SyncDirection::FromDevice));
    assert_eq!(shown(&state), Some((2, SyncDirection::ToDevice)));
}

#[test]
fn a_reply_after_a_switch_to_another_library_and_back_opens_no_review() {
    let mut state = ViewState::default();
    state.library.current = Some(library());
    let asked = ask(&mut state, SyncDirection::ToDevice);
    state.select_library(LibraryId("work".to_owned()));
    state.select_library(library());
    state.apply_sync_preview(&asked, reply(1, SyncDirection::ToDevice));
    assert_eq!(shown(&state), None);
}
