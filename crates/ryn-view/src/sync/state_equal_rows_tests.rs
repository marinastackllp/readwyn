//! "Keep finished books" in the review of a device sync asks for a new preview. Two
//! highlights of one book with the same words, note, and colour give two equal rows: each
//! of them keeps its own tick, so the next "Apply" does not delete the highlight that the
//! user unticked to keep.

use std::path::PathBuf;
use std::time::Duration;

use ryn_api::{HighlightColor, HighlightVersion};

use super::*;

const DEVICE: &str = "/reader";

/// The rows of one book in a review with many highlights.
const MANY: u32 = 150_000;

/// The deletion of a highlight `text` of the book.
fn deletion(id: u32, text: String) -> SyncRow {
    SyncRow {
        id,
        book: BookId(1),
        book_title: "Emma".into(),
        item: SyncItem::TargetOnlyHighlight {
            text,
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

/// A plan of Device → Readwyn with "Merge" off.
fn reply(id: u64, rows: Vec<SyncRow>) -> SyncPreviewReply {
    SyncPreviewReply {
        preview: SyncPreview {
            id,
            direction: SyncDirection::FromDevice,
            device_name: "Clara 2E".into(),
            rows,
            notes: Vec::new(),
            left_out: Vec::new(),
            left_out_rows: Vec::new(),
            unread_highlights: Vec::new(),
            notice: None,
        },
        rows: Vec::new(),
        options: DeviceOptions {
            merge: false,
            ..DeviceOptions::default()
        },
    }
}

/// The rows that "Apply" leaves out: the user unticks the rows `unticked` of a review of
/// the rows `before`, and a new preview brings the rows `after`.
fn left_out_of(before: Vec<SyncRow>, unticked: &[u32], after: Vec<SyncRow>) -> Vec<u32> {
    let mut sync = SyncState::default();
    sync.apply_preview(reply(1, before), PathBuf::from(DEVICE));
    let dialog = sync.dialog.as_mut().expect("the review is open");
    for row in unticked {
        dialog.toggle_row(*row);
    }
    sync.apply_preview(reply(2, after), PathBuf::from(DEVICE));
    let (apply, _) = sync
        .apply_sync_request(Some(LibraryId("main".to_owned())))
        .expect("the review applies");
    apply.choices.unchecked.into_iter().collect()
}

/// [`left_out_of`] with equal rows: each row is the deletion of a highlight "the" of the
/// book, because the reader marked the word at more than one place.
fn left_out(before: &[u32], unticked: &[u32], after: &[u32]) -> Vec<u32> {
    let equal = |ids: &[u32]| ids.iter().map(|id| deletion(*id, "the".into())).collect();
    left_out_of(equal(before), unticked, equal(after))
}

#[test]
fn each_of_two_equal_rows_keeps_its_own_tick() {
    assert_eq!(
        left_out(&[1, 2], &[2], &[1, 2]),
        [2],
        "the user unticked only the second of two equal deletions"
    );
    assert_eq!(
        left_out(&[1, 2], &[1], &[1, 2]),
        [1],
        "the user unticked only the first of two equal deletions"
    );
}

/// The device changed between the two reads, so nothing says which of the equal rows the
/// user unticked: no highlight goes that the user can have chosen to keep.
#[test]
fn equal_rows_of_another_number_stay_unticked_if_one_of_them_was() {
    assert_eq!(left_out(&[1, 2], &[2], &[1]), [1]);
    assert_eq!(left_out(&[1, 2], &[2], &[1, 2, 3]), [1, 2, 3]);
    assert_eq!(
        left_out(&[1, 2], &[], &[1]),
        [0u32; 0],
        "the user unticked nothing"
    );
}

/// The highlights come from the device, so a book can have very many of them: the match of
/// the two reviews is linear (`docs/security.md`, "A lookup in a list of the data uses a map
/// or an index"). Half of the rows are equal, and half of them have words of their own.
#[test]
fn the_ticks_of_a_book_with_many_highlights_cost_a_look_up_each() {
    let rows = || -> Vec<SyncRow> {
        (0..MANY)
            .map(|id| match id % 2 {
                0 => deletion(id, "the".into()),
                _ => deletion(id, format!("highlight {id}")),
            })
            .collect()
    };
    let unticked: Vec<u32> = (0..MANY).filter(|id| id % 3 == 0).collect();
    let kept = unticked.clone();
    // The CPU time (`ryn_test_rules::cpu`): the whole test took 1.8 s under nextest on
    // 2026-12-23, so the budget is about eight times that.
    let left_out = ryn_test_rules::cpu::within(
        Duration::from_secs(15),
        &format!("the ticks of a book with {MANY} highlights in a new preview"),
        move || left_out_of(rows(), &unticked, rows()),
    );
    assert!(left_out == kept, "each row keeps its own tick");
}
