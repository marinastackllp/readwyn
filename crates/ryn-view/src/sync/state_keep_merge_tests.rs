use std::path::PathBuf;

use ryn_api::{HighlightColor, HighlightVersion, SyncItem};

use super::*;

const DEVICE: &str = "/reader";

fn library() -> LibraryId {
    LibraryId("main".to_owned())
}

fn reply(id: u64, direction: SyncDirection, options: DeviceOptions) -> SyncPreviewReply {
    SyncPreviewReply {
        preview: SyncPreview {
            id,
            direction,
            device_name: "Clara 2E".into(),
            rows: vec![SyncRow {
                id: 1,
                book: BookId(1),
                book_title: "Emma".into(),
                item: SyncItem::TargetOnlyHighlight {
                    text: "Badly done, Emma!".into(),
                    version: HighlightVersion {
                        note: Some("The turning point of the book.".into()),
                        color: HighlightColor::Pink,
                    },
                },
                target_newer: false,
                target_modified: None,
                moves_back: false,
                device_ahead: false,
            }],
            notes: Vec::new(),
            left_out: Vec::new(),
            left_out_rows: Vec::new(),
            unread_highlights: Vec::new(),
            placed_highlights: 0,
            notice: None,
        },
        rows: Vec::new(),
        options,
    }
}

fn review(merge: bool) -> SyncState {
    let mut sync = SyncState::default();
    let options = DeviceOptions {
        merge,
        ..DeviceOptions::default()
    };
    sync.apply_preview(
        reply(1, SyncDirection::FromDevice, options),
        PathBuf::from(DEVICE),
    );
    sync
}

fn click_keep_finished(sync: &mut SyncState) -> DeviceOptions {
    let request = sync
        .keep_finished_preview_request(Some(library()))
        .expect("the review reads the device again");
    request.options_over(DeviceOptions::default())
}

fn dialog(sync: &mut SyncState) -> &mut SyncDialog {
    sync.dialog.as_mut().expect("the review is open")
}

#[test]
fn merge_that_the_user_changes_during_the_read_stays() {
    for before in [false, true] {
        let mut sync = review(before);
        let asked = click_keep_finished(&mut sync);
        dialog(&mut sync).toggle_merge();
        sync.apply_preview(
            reply(2, SyncDirection::FromDevice, asked),
            PathBuf::from(DEVICE),
        );
        assert_eq!(
            dialog(&mut sync).keep_finished,
            asked.skip_finished_when_reopened,
            "\"Keep finished books\" comes from the new preview"
        );

        let (apply, _) = sync
            .apply_sync_request(Some(library()))
            .expect("the review applies");
        assert_eq!(apply.preview, 2);
        assert_eq!(
            apply.choices.merge, !before,
            "the reply undid the click on \"Merge\" (it was {before} before the click)"
        );
    }
}

#[test]
fn merge_stays_also_if_the_other_tab_shows_when_the_reply_comes() {
    let mut sync = review(false);
    sync.apply_preview(
        reply(2, SyncDirection::ToDevice, DeviceOptions::default()),
        PathBuf::from(DEVICE),
    );
    assert!(sync.show_kept_direction(SyncDirection::FromDevice));

    let asked = click_keep_finished(&mut sync);
    dialog(&mut sync).toggle_merge();
    assert!(sync.show_kept_direction(SyncDirection::ToDevice));
    sync.apply_preview(
        reply(3, SyncDirection::FromDevice, asked),
        PathBuf::from(DEVICE),
    );

    sync.show_kept_direction(SyncDirection::FromDevice);
    let shown = dialog(&mut sync);
    assert_eq!(shown.preview.id, 3);
    assert!(
        shown.choices().merge,
        "the reply undid the click on \"Merge\" in Device → Readwyn"
    );
}
