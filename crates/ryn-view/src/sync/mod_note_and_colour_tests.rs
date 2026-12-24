use ryn_api::{BookId, HighlightVersion};

use super::*;

const LONGER: &str = "I am no bird; and no net ensnares me";

fn update(
    from: (Option<&str>, HighlightColor),
    to: (Option<&str>, HighlightColor),
    new_words: bool,
) -> SyncRow {
    let version = |(note, color): (Option<&str>, HighlightColor)| HighlightVersion {
        note: note.map(str::to_owned),
        color,
    };
    SyncRow {
        id: 1,
        book: BookId(1),
        book_title: "Jane Eyre".into(),
        item: SyncItem::UpdateHighlight {
            text: LONGER.into(),
            from: version(from),
            to: version(to),
            new_words,
        },
        target_newer: false,
        target_modified: None,
        moves_back: false,
        device_ahead: false,
    }
}

fn spoken(row: &SyncRow, merge: bool, hint: Option<&RowHint>) -> String {
    review_row_spoken(
        &row_changes(row, merge, SyncDirection::FromDevice, "Kobo"),
        hint,
    )
}

fn labels(row: &SyncRow, merge: bool) -> Vec<String> {
    row_changes(row, merge, SyncDirection::FromDevice, "Kobo")
        .iter()
        .map(|change| change_label(change.kind, change.field))
        .collect()
}

#[test]
fn a_new_note_with_another_colour_shows_both_changes() {
    let row = update(
        (None, HighlightColor::Blue),
        (Some("Yes"), HighlightColor::Yellow),
        false,
    );
    assert_eq!(labels(&row, true), ["Add · Note", "Update · Colour"]);
    assert_eq!(
        spoken(&row, true, None),
        "Note, new: “Yes”. Colour, changed: Blue to Yellow"
    );
    let later = RowHint::After("· changed here later".into());
    assert_eq!(
        spoken(&row, true, Some(&later)),
        "Note, new: “Yes”. Colour, changed: Blue to Yellow. changed here later"
    );
}

#[test]
fn a_note_that_changes_with_the_words_shows_both_changes() {
    let row = update(
        (Some("No"), HighlightColor::Blue),
        (Some("Yes"), HighlightColor::Blue),
        true,
    );
    assert_eq!(labels(&row, true), ["Update · Note", "Update · Highlight"]);
    assert_eq!(
        spoken(&row, true, None),
        format!("Note, changed: No to Yes. Highlight, changed: {LONGER}")
    );
}

#[test]
fn a_highlight_with_one_change_shows_one_change() {
    let blue = (Some("Mine"), HighlightColor::Blue);
    let colour = update(blue, (None, HighlightColor::Yellow), false);
    assert_eq!(labels(&colour, true), ["Update · Colour"]);
    let note = update(blue, (None, HighlightColor::Blue), false);
    assert_eq!(labels(&note, true), ["Keep · Note"]);
    assert_eq!(labels(&note, false), ["Delete · Note"]);
}
