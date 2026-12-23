//! The first turn of the tabs of a review to a direction that never showed: the tabs turn
//! at once, and the lines follow when the read of the device replies. Otherwise the first
//! arrow key reads the device with the tabs as they were, and Orca says only "Reading the
//! device…" and not the tab.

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

    // The end of a frame does not turn the tabs back while the read runs.
    assert!(!sync.finish_turn());
    assert_eq!(
        sync.dialog.as_ref().map(|d| d.tab_direction()),
        Some(SyncDirection::ToDevice)
    );

    // The reply shows the lines of the tab.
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
