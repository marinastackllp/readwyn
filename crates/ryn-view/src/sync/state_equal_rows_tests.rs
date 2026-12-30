use std::path::PathBuf;

use ryn_api::{HighlightColor, HighlightVersion};

use super::*;

const DEVICE: &str = "/reader";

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
            placed_highlights: 0,
            notice: None,
        },
        rows: Vec::new(),
        options: DeviceOptions {
            merge: false,
            ..DeviceOptions::default()
        },
    }
}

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

#[test]
fn the_ticks_of_a_book_with_many_highlights_cost_a_look_up_each() {
    let input = |many: usize| {
        let rows = |_| -> Vec<SyncRow> {
            (0..many as u32)
                .map(|id| match id % 2 {
                    0 => deletion(id, "the".into()),
                    _ => deletion(id, format!("highlight {id}")),
                })
                .collect()
        };
        let unticked: Vec<u32> = (0..many as u32).filter(|id| id % 3 == 0).collect();
        ([(); 2].map(rows), unticked)
    };
    ryn_test_rules::cpu::assert_linear(
        "the ticks of a book with many highlights in a new preview",
        400,
        input,
        |([before, after], unticked)| {
            let left_out = left_out_of(before, &unticked, after);
            assert!(left_out == unticked, "each row keeps its own tick");
        },
    );
}
