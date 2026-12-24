use super::*;
use ryn_api::{HighlightColor, HighlightVersion, SyncItem};

fn kobo_only(id: u32, book: u64, text: &str) -> SyncRow {
    SyncRow {
        id,
        book: BookId(book),
        book_title: "Dracula".into(),
        item: SyncItem::TargetOnlyHighlight {
            text: text.into(),
            version: HighlightVersion {
                note: Some("my note".into()),
                color: HighlightColor::Yellow,
            },
        },
        target_newer: false,
        target_modified: None,
        moves_back: false,
        device_ahead: false,
    }
}

#[test]
fn the_checkbox_of_a_book_unticks_every_change_under_it_when_two_books_share_a_title() {
    let mut dialog = SyncDialog::new(SyncPreview {
        id: 9,
        direction: SyncDirection::ToDevice,
        device_name: "Kobo Clara 2E".into(),
        rows: vec![
            kobo_only(1, 1, "the blood is the life"),
            kobo_only(2, 2, "listen to them, the children of the night"),
            kobo_only(3, 1, "I am Dracula"),
            kobo_only(4, 2, "the dead travel fast"),
        ],
        notes: Vec::new(),
        left_out: Vec::new(),
        left_out_rows: Vec::new(),
        unread_highlights: Vec::new(),
        placed_highlights: 0,
        notice: None,
    });
    dialog.toggle_merge();
    assert!(!dialog.merge);

    let (book, rows): (BookId, Vec<u32>) = {
        let groups = dialog.groups();
        let (_, rows) = &groups[0];
        (rows[0].book, rows.iter().map(|r| r.id).collect())
    };
    assert_eq!(dialog.group_check(book), GroupCheck::On);

    dialog.toggle_group(book);

    let still_ticked: Vec<u32> = rows
        .iter()
        .copied()
        .filter(|id| dialog.is_checked(*id))
        .collect();
    assert!(
        still_ticked.is_empty(),
        "after the user unticked the group \"Dracula\", the rows {still_ticked:?} under it \
         stay ticked, and Apply deletes those highlights on the Kobo"
    );
    let choices = dialog.choices();
    for id in rows {
        assert!(
            choices.unchecked.contains(&id),
            "row {id} goes to the apply"
        );
    }
}
