use ryn_api::{BookId, ChangeKind, HighlightVersion};

use super::*;

const LONGER: &str = "I am no bird; and no net ensnares me";

fn new_words(from: Option<&str>, to: Option<&str>) -> SyncRow {
    let version = |note: Option<&str>| HighlightVersion {
        note: note.map(str::to_owned),
        color: HighlightColor::Yellow,
    };
    SyncRow {
        id: 1,
        book: BookId(1),
        book_title: "Jane Eyre".into(),
        item: SyncItem::UpdateHighlight {
            text: LONGER.into(),
            from: version(from),
            to: version(to),
            new_words: true,
        },
        target_newer: false,
        target_modified: None,
        moves_back: false,
        device_ahead: false,
    }
}

#[test]
fn a_highlight_that_got_longer_on_the_kindle_shows_its_new_words() {
    for row in [new_words(None, None), new_words(Some("Mine"), None)] {
        let (kind, field) = row.change(true);
        assert_eq!((kind, field), (ChangeKind::Update, "Highlight"));
        let content = row_content(&row, true, SyncDirection::FromDevice, "Kindle");
        assert_eq!(
            content,
            RowContent::Quote {
                text: LONGER.into(),
                color: HighlightColor::Yellow,
                note: None,
                quiet: false
            }
        );
        assert_eq!(
            review_change_spoken(kind, field, &content, None),
            format!("Highlight, changed: {LONGER}")
        );
        assert_eq!(review_kinds_spoken(&[row], true), "1 highlight");
    }
}
