//! "Keep finished books" in the review of a device sync asks for a new preview. The rows
//! that the user unticked stay unticked in the new review, so the next "Apply" does not
//! delete the highlights that the user unticked to keep.

use std::path::PathBuf;

use ryn_api::{HighlightColor, HighlightVersion, SyncItem};

use super::*;

fn row(id: u32, book: u64, title: &str, item: SyncItem) -> SyncRow {
    SyncRow {
        id,
        book: BookId(book),
        book_title: title.into(),
        item,
        target_newer: false,
        target_modified: None,
        moves_back: false,
        device_ahead: false,
    }
}

/// The plan of Device → Readwyn. Row 2 is a highlight with a note that only the library
/// has: with "Merge" off, the sync deletes it from the library.
fn preview(id: u64) -> SyncPreview {
    SyncPreview {
        id,
        direction: SyncDirection::FromDevice,
        device_name: "Kobo Clara 2E".into(),
        rows: vec![
            row(
                1,
                1,
                "Dune",
                SyncItem::AddHighlight {
                    text: "Fear is the mind-killer.".into(),
                    version: HighlightVersion {
                        note: None,
                        color: HighlightColor::Yellow,
                    },
                },
            ),
            row(
                2,
                2,
                "Emma",
                SyncItem::TargetOnlyHighlight {
                    text: "Badly done, Emma!".into(),
                    version: HighlightVersion {
                        note: Some("The turning point of the book.".into()),
                        color: HighlightColor::Pink,
                    },
                },
            ),
        ],
        notes: Vec::new(),
        left_out: Vec::new(),
        left_out_rows: Vec::new(),
        unread_highlights: Vec::new(),
        notice: None,
    }
}

#[test]
fn keep_finished_in_the_review_keeps_the_rows_that_the_user_unticked() {
    let library = LibraryId("main".to_owned());
    let device = PathBuf::from("/Volumes/KOBOeReader");
    let mut sync = SyncState::default();

    // The review opens with "Merge" off: row 2 deletes a highlight of the library.
    let options = DeviceOptions {
        merge: false,
        ..DeviceOptions::default()
    };
    sync.apply_preview(
        SyncPreviewReply {
            preview: preview(1),
            rows: Vec::new(),
            options,
        },
        device.clone(),
    );
    let dialog = sync.dialog.as_mut().expect("the review is open");
    assert!(
        dialog.checkable(&dialog.preview.rows[1]),
        "row 2 is a deletion"
    );
    // The user unticks the deletion, to keep the highlight and its note.
    dialog.toggle_row(2);
    assert!(!dialog.is_checked(2));

    // The user then ticks "Keep finished books" in the review. The review asks again.
    let request = sync
        .keep_finished_preview_request(Some(library.clone()))
        .expect("the review asks for a new preview");
    let asked = request.options_over(request.options.unwrap_or_default());
    assert!(asked.skip_finished_when_reopened);
    assert!(!asked.merge, "the review keeps its merge option");
    // The backend answers with the same changes (no book of the plan is finished).
    sync.apply_preview(
        SyncPreviewReply {
            preview: preview(2),
            rows: Vec::new(),
            options: asked,
        },
        request.device.clone(),
    );

    // The user presses "Apply".
    let (apply, _) = sync
        .apply_sync_request(Some(library))
        .expect("the review applies");
    assert!(!apply.choices.merge);
    assert!(
        apply.choices.unchecked.contains(&2),
        "after \"Keep finished books\" the review ticked again the deletion that the user \
         unticked, so Apply deletes the highlight \"Badly done, Emma!\" and its note from the \
         library (unchecked rows sent: {:?})",
        apply.choices.unchecked
    );
}
