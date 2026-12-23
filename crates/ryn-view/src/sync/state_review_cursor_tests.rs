//! A key of the lines of the review that does not move the cursor keeps where the cursor
//! came from: otherwise ↓ on the last line makes the line say its book again
//! (`docs/ui/accessibility.md`, "The robots").

use super::*;
use ryn_api::{SyncField, SyncItem};

fn progress(id: u32, book: u64, title: &str) -> SyncRow {
    SyncRow {
        id,
        book: BookId(book),
        book_title: title.into(),
        item: SyncItem::Field {
            field: SyncField::Progress,
            from: None,
            to: "1%".into(),
        },
        target_newer: false,
        target_modified: None,
        moves_back: false,
        device_ahead: false,
    }
}

/// Two books: Aram with one change, then Middlemarch with two. The lines are: 0 Aram, 1
/// its change, 2 Middlemarch, 3 and 4 its changes.
fn review() -> SyncDialog {
    SyncDialog::new(SyncPreview {
        id: 1,
        direction: SyncDirection::FromDevice,
        device_name: "Kindle".into(),
        rows: vec![
            progress(1, 1, "Aram"),
            progress(2, 2, "Middlemarch"),
            progress(3, 2, "Middlemarch"),
        ],
        notes: Vec::new(),
        left_out: Vec::new(),
        left_out_rows: Vec::new(),
        unread_highlights: Vec::new(),
        notice: None,
    })
}

#[test]
fn a_key_against_the_last_line_keeps_the_line_within_its_book() {
    let mut dialog = review();
    assert!(dialog.cursor_key("pagedown"));
    assert!(dialog.cursor_key("down"));
    assert!(dialog.cursor_key("down"));
    assert_eq!(dialog.cursor_line(), Some(4));
    assert!(dialog.cursor_within_its_book());
    // ↓ and End on the last line are keys of the lines, and the cursor stays.
    assert!(dialog.cursor_key("down"));
    assert_eq!(dialog.cursor_line(), Some(4));
    assert!(
        dialog.cursor_within_its_book(),
        "↓ on the last line made the line say its book again"
    );
    assert!(dialog.cursor_key("end"));
    assert!(dialog.cursor_within_its_book());
}

#[test]
fn a_key_against_the_first_line_keeps_where_the_cursor_came_from() {
    let mut dialog = review();
    assert!(dialog.cursor_key("down"));
    assert!(dialog.cursor_key("up"));
    assert_eq!(dialog.cursor_line(), Some(0));
    let came_from = dialog.came_from;
    assert!(dialog.cursor_key("up"));
    assert!(dialog.cursor_key("home"));
    assert_eq!(dialog.came_from, came_from);
}
