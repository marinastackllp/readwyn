use std::path::PathBuf;

use super::*;

fn reply(id: u64, direction: SyncDirection) -> SyncPreviewReply {
    SyncPreviewReply {
        preview: SyncPreview {
            id,
            direction,
            device_name: "Kobo Clara 2E".into(),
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

#[test]
fn the_tabs_turn_before_the_read_of_a_direction_that_never_showed() {
    let library = LibraryId("main".to_owned());
    let device = PathBuf::from("/Volumes/KOBOeReader");
    let mut sync = SyncState::default();
    sync.apply_preview(reply(1, SyncDirection::FromDevice), device.clone());

    assert!(sync.turn_before_read(SyncDirection::ToDevice));
    let shown = sync.dialog.as_ref().expect("the review is open");
    assert_eq!(shown.tab_direction(), SyncDirection::ToDevice);
    assert_eq!(shown.preview.id, 1, "the lines stay until the read replies");
    assert_eq!(shown.turning_to_kept(), None, "no kept review to show");
    assert!(
        sync.direction_preview_request(Some(library), SyncDirection::ToDevice)
            .is_some(),
        "the device is read for the tab"
    );

    assert!(!sync.finish_turn());
    assert_eq!(
        sync.dialog.as_ref().map(|d| d.tab_direction()),
        Some(SyncDirection::ToDevice)
    );

    sync.apply_preview(reply(2, SyncDirection::ToDevice), device);
    let shown = sync.dialog.as_ref().expect("the review is open");
    assert_eq!(shown.preview.id, 2);
    assert_eq!(shown.turning, None);
    assert_eq!(shown.tab_direction(), SyncDirection::ToDevice);
}

#[test]
fn a_turn_before_the_read_needs_a_direction_that_never_showed() {
    let device = PathBuf::from("/Volumes/KOBOeReader");
    let mut sync = SyncState::default();
    assert!(!sync.turn_before_read(SyncDirection::ToDevice), "no review");
    sync.apply_preview(reply(1, SyncDirection::FromDevice), device.clone());
    assert!(
        !sync.turn_before_read(SyncDirection::FromDevice),
        "the review shows Device → Readwyn already"
    );
    sync.apply_preview(reply(2, SyncDirection::ToDevice), device);
    assert!(
        !sync.turn_before_read(SyncDirection::FromDevice),
        "Device → Readwyn showed: its kept review shows again without a read"
    );
    assert!(sync.turn_to_kept(SyncDirection::FromDevice));
}

#[test]
fn a_turn_back_before_the_reply_shows_the_tab_of_the_lines() {
    let device = PathBuf::from("/Volumes/KOBOeReader");
    let mut sync = SyncState::default();
    sync.apply_preview(reply(1, SyncDirection::FromDevice), device);
    assert!(sync.turn_before_read(SyncDirection::ToDevice));
    assert!(
        sync.turn_to_kept(SyncDirection::FromDevice),
        "the tabs turn back to the lines that show"
    );
    assert_eq!(
        sync.dialog.as_ref().map(|d| d.tab_direction()),
        Some(SyncDirection::FromDevice)
    );
}

fn main_library() -> LibraryId {
    LibraryId("main".to_owned())
}

fn lost() -> ApiError {
    ApiError::new(ErrorKind::Network, "The other Mac does not answer.")
}

fn turned_before_the_read() -> (ViewState, SyncPreviewRequest) {
    let mut state = ViewState::default();
    state.library.current = Some(main_library());
    state.sync.apply_preview(
        reply(1, SyncDirection::FromDevice),
        PathBuf::from("/reader"),
    );
    let asked = state
        .sync
        .direction_preview_request(Some(main_library()), SyncDirection::ToDevice)
        .expect("Readwyn → Device never showed");
    assert!(state.sync.turn_before_read(SyncDirection::ToDevice));
    (state, asked)
}

fn tab(state: &ViewState) -> Option<SyncDirection> {
    state.sync.dialog.as_ref().map(SyncDialog::tab_direction)
}

#[test]
fn apply_waits_for_the_lines_of_the_tab_that_shows() {
    let (mut state, asked) = turned_before_the_read();
    assert_eq!(
        state
            .sync
            .apply_sync_request(Some(main_library()))
            .map(|(_, summary)| summary.direction),
        None,
        "the tab shows Readwyn → Device, and the lines are of Device → Readwyn"
    );
    assert_eq!(tab(&state), Some(SyncDirection::ToDevice));
    assert!(state.sync.dialog.as_ref().is_some_and(|d| d.reads_tab()));

    state.apply_sync_preview_reply(&asked, Ok(reply(2, SyncDirection::ToDevice)));
    assert!(state.sync.dialog.as_ref().is_some_and(|d| !d.reads_tab()));
    let (apply, summary) = state
        .sync
        .apply_sync_request(Some(main_library()))
        .expect("the review applies");
    assert_eq!(apply.preview, 2);
    assert_eq!(summary.direction, SyncDirection::ToDevice);
}

#[test]
fn a_failed_read_of_the_other_direction_turns_the_tabs_back_to_the_lines() {
    let (mut state, asked) = turned_before_the_read();
    state.apply_sync_preview_reply(&asked, Err(lost()));
    assert_eq!(tab(&state), Some(SyncDirection::FromDevice));
    let said = ryn_text::text!("sync-changes-not-loaded", reason = lost().message.as_str());
    assert_eq!(state.notices.message, Some(said));
    let (apply, summary) = state
        .sync
        .apply_sync_request(Some(main_library()))
        .expect("the review applies");
    assert_eq!(apply.preview, 1);
    assert_eq!(summary.direction, SyncDirection::FromDevice);
}

#[test]
fn a_failed_read_that_the_tabs_do_not_wait_for_turns_nothing() {
    let (mut state, turn) = turned_before_the_read();
    let keep = state
        .sync
        .keep_finished_preview_request(Some(main_library()))
        .expect("the review is open");
    state.apply_sync_preview_reply(&keep, Err(lost()));
    assert_eq!(tab(&state), Some(SyncDirection::ToDevice));

    assert!(state.sync.close_review().is_some());
    let again = state
        .sync
        .preview_request(
            Some(main_library()),
            PathBuf::from("/reader"),
            SyncDirection::FromDevice,
            None,
        )
        .expect("a library shows");
    state.apply_sync_preview(&again, reply(3, SyncDirection::FromDevice));
    assert!(state.sync.turn_before_read(SyncDirection::ToDevice));
    state.apply_sync_preview_reply(&turn, Err(lost()));
    assert_eq!(
        tab(&state),
        Some(SyncDirection::ToDevice),
        "a read of the review before ended the turn of this review"
    );
}
