//! The two directions of the review of a device sync: a direction that showed already shows
//! again at once, with the ticks that the user changed, and without a new read of the
//! device. Otherwise each arrow key on the tabs reads the device again, and a screen reader
//! says "Reading the device" before the name of the tab.

use std::path::PathBuf;

use ryn_api::{HighlightColor, HighlightVersion, SyncItem};

use super::*;

fn row(id: u32, book: u64, title: &str) -> SyncRow {
    SyncRow {
        id,
        book: BookId(book),
        book_title: title.into(),
        item: SyncItem::AddHighlight {
            text: format!("A line of {title}"),
            version: HighlightVersion {
                note: None,
                color: HighlightColor::Yellow,
            },
        },
        target_newer: false,
        target_modified: None,
        moves_back: false,
        device_ahead: false,
    }
}

fn reply(id: u64, direction: SyncDirection) -> SyncPreviewReply {
    SyncPreviewReply {
        preview: SyncPreview {
            id,
            direction,
            device_name: "Kobo Clara 2E".into(),
            rows: vec![row(1, 1, "Dune"), row(2, 2, "Emma")],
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
fn a_direction_that_showed_shows_again_without_a_read_of_the_device() {
    let library = LibraryId("main".to_owned());
    let device = PathBuf::from("/Volumes/KOBOeReader");
    let mut sync = SyncState::default();
    sync.apply_preview(reply(1, SyncDirection::FromDevice), device.clone());
    // The user unticks Emma, and goes to the other tab, which the device reads.
    sync.dialog
        .as_mut()
        .expect("the review is open")
        .toggle_row(2);
    assert!(
        !sync.show_kept_direction(SyncDirection::ToDevice),
        "Readwyn → Device has not shown yet: the device reads it"
    );
    sync.apply_preview(reply(2, SyncDirection::ToDevice), device.clone());

    // Back to Device → Readwyn: it shows at once, as the user left it.
    assert!(sync.show_kept_direction(SyncDirection::FromDevice));
    let shown = sync.dialog.as_ref().expect("the review is open");
    assert_eq!(shown.preview.direction, SyncDirection::FromDevice);
    assert_eq!(shown.preview.id, 1);
    assert!(!shown.is_checked(2), "the user unticked Emma");
    assert_eq!(shown.device.as_ref(), Some(&device));
    assert!(
        sync.direction_preview_request(Some(library.clone()), SyncDirection::FromDevice)
            .is_none(),
        "no read of the device for the tab that shows"
    );

    // And again to Readwyn → Device, which showed too.
    assert!(sync.show_kept_direction(SyncDirection::ToDevice));
    assert_eq!(
        sync.dialog.as_ref().map(|d| d.preview.id),
        Some(2),
        "the preview of Readwyn → Device"
    );
    assert!(sync.show_kept_direction(SyncDirection::FromDevice));

    // "Apply" applies the preview that shows, with its ticks.
    let (apply, summary) = sync
        .apply_sync_request(Some(library))
        .expect("the review applies");
    assert_eq!(apply.preview, 1);
    assert!(apply.choices.unchecked.contains(&2));
    assert_eq!(summary.direction, SyncDirection::FromDevice);
}

#[test]
fn a_new_preview_of_the_direction_that_shows_keeps_the_other_direction() {
    let device = PathBuf::from("/Volumes/KOBOeReader");
    let mut sync = SyncState::default();
    sync.apply_preview(reply(1, SyncDirection::FromDevice), device.clone());
    sync.apply_preview(reply(2, SyncDirection::ToDevice), device.clone());
    assert!(sync.show_kept_direction(SyncDirection::FromDevice));
    // "Keep finished books" reads Device → Readwyn again.
    sync.apply_preview(reply(3, SyncDirection::FromDevice), device.clone());
    assert!(sync.show_kept_direction(SyncDirection::ToDevice));
    assert_eq!(sync.dialog.as_ref().map(|d| d.preview.id), Some(2));
    assert!(sync.show_kept_direction(SyncDirection::FromDevice));
    assert_eq!(
        sync.dialog.as_ref().map(|d| d.preview.id),
        Some(3),
        "the newer preview of Device → Readwyn"
    );
}

#[test]
fn the_review_of_another_device_keeps_nothing() {
    let mut sync = SyncState::default();
    sync.apply_preview(
        reply(1, SyncDirection::FromDevice),
        PathBuf::from("/Volumes/KOBOeReader"),
    );
    sync.apply_preview(
        reply(2, SyncDirection::ToDevice),
        PathBuf::from("/Volumes/Kindle"),
    );
    assert!(!sync.show_kept_direction(SyncDirection::FromDevice));
    assert_eq!(sync.dialog.as_ref().map(|d| d.preview.id), Some(2));
}

/// ← back to Device → Readwyn turns the tabs first, and the lines follow at the end of the
/// turn. With the focus on the tab in the same update of the tree as its 245 lines, Orca
/// names the tab only after the events of every line.
#[test]
fn the_tabs_turn_to_a_kept_direction_before_its_lines() {
    let device = PathBuf::from("/Volumes/KOBOeReader");
    let mut sync = SyncState::default();
    sync.apply_preview(reply(1, SyncDirection::FromDevice), device.clone());
    sync.apply_preview(reply(2, SyncDirection::ToDevice), device.clone());

    assert!(sync.turn_to_kept(SyncDirection::FromDevice));
    let shown = sync.dialog.as_ref().expect("the review is open");
    assert_eq!(shown.tab_direction(), SyncDirection::FromDevice);
    assert_eq!(shown.preview.id, 2, "the lines of Readwyn → Device stay");
    assert!(
        sync.turn_to_kept(SyncDirection::FromDevice),
        "a second turn to the same tab reads nothing"
    );
    assert_eq!(
        sync.dialog.as_ref().map(|d| d.tab_direction()),
        Some(SyncDirection::FromDevice)
    );

    assert!(sync.finish_turn());
    let shown = sync.dialog.as_ref().expect("the review is open");
    assert_eq!(shown.preview.id, 1, "the lines of Device → Readwyn");
    assert_eq!(shown.tab_direction(), SyncDirection::FromDevice);
    assert_eq!(shown.turning, None);
    assert!(!sync.finish_turn(), "the turn ended");

    // A turn that goes back before its end leaves the lines as they are.
    assert!(sync.turn_to_kept(SyncDirection::ToDevice));
    assert!(sync.turn_to_kept(SyncDirection::FromDevice));
    let shown = sync.dialog.as_ref().expect("the review is open");
    assert_eq!(shown.tab_direction(), SyncDirection::FromDevice);
    assert_eq!(shown.preview.id, 1);
    assert!(!sync.finish_turn());
    assert!(
        !sync.turn_to_kept(SyncDirection::FromDevice),
        "the tabs show Device → Readwyn already"
    );
}

#[test]
fn a_direction_that_did_not_show_turns_nothing() {
    let mut sync = SyncState::default();
    assert!(!sync.turn_to_kept(SyncDirection::ToDevice), "no review");
    sync.apply_preview(
        reply(1, SyncDirection::FromDevice),
        PathBuf::from("/Volumes/KOBOeReader"),
    );
    assert!(
        !sync.turn_to_kept(SyncDirection::ToDevice),
        "Readwyn → Device has not shown yet: the device reads it"
    );
    let shown = sync.dialog.as_ref().expect("the review is open");
    assert_eq!(shown.tab_direction(), SyncDirection::FromDevice);
    assert!(!sync.finish_turn());
}
