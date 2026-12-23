//! The lines of the review say the book of a change only when the cursor comes to the
//! change from outside its book (`docs/ui/accessibility.md`, "The robots").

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
fn down_from_the_head_of_a_book_to_its_change_stays_within_the_book() {
    let mut dialog = review();
    assert!(
        !dialog.cursor_within_its_book(),
        "the review opens on a book"
    );
    assert!(dialog.cursor_key("down"));
    assert_eq!(dialog.cursor_line(), Some(1));
    assert!(
        dialog.cursor_within_its_book(),
        "Down from the head of Aram"
    );
    // From the change of Aram to the head of the next book, then into its changes.
    assert!(dialog.cursor_key("down"));
    assert!(!dialog.cursor_within_its_book(), "the head of Middlemarch");
    assert!(dialog.cursor_key("down"));
    assert!(dialog.cursor_within_its_book());
    assert!(dialog.cursor_key("down"));
    assert!(
        dialog.cursor_within_its_book(),
        "from a change of the same book"
    );
}

#[test]
fn a_change_that_the_cursor_reaches_from_another_book_says_its_book() {
    let mut dialog = review();
    // End goes from the head of Aram to the last change of Middlemarch.
    assert!(dialog.cursor_key("end"));
    assert_eq!(dialog.cursor_line(), Some(4));
    assert!(!dialog.cursor_within_its_book());
    // Up from the head of Middlemarch to the change of Aram.
    assert!(dialog.cursor_key("pageup"));
    assert_eq!(dialog.cursor_line(), Some(2));
    assert!(dialog.cursor_key("up"));
    assert_eq!(dialog.cursor_line(), Some(1));
    assert!(
        !dialog.cursor_within_its_book(),
        "from the head of another book"
    );
    // A click puts the cursor on a line without a key.
    dialog.press_line(3);
    assert!(!dialog.cursor_within_its_book());
}
