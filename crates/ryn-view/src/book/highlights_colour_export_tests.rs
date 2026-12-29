use super::*;
use ryn_api::{AnnotationKind, HighlightChange};

fn highlight(color: HighlightColor) -> Annotation {
    Annotation {
        id: "tea".into(),
        source: "mac".into(),
        kind: AnnotationKind::Highlight,
        color,
        text: "The log book lay open on the table.".into(),
        note: Some("Ask about the tea".into()),
        chapter_title: Some("The Lamp Room".into()),
        chapter_index: Some(0),
        chapter_progress: 0.0,
        created: None,
        modified: None,
        context: None,
        anchor: None,
        location: None,
        page: Some(PageNumber::Print("1".into())),
    }
}

#[test]
fn the_colour_button_says_the_colour_of_its_highlight() {
    assert_eq!(colour_label(HighlightColor::Yellow), "Colour: Yellow");
    assert_eq!(
        colour_saved(HighlightColor::Pink),
        "The highlight is now Pink"
    );
}

#[test]
fn a_pick_of_another_colour_than_the_last_pick_changes_only_the_colour() {
    use HighlightColor::{Pink, Yellow};
    let yellow = highlight(Yellow);
    for (last, pick, changes) in [
        (None, Yellow, false),
        (None, Pink, true),
        (Some(Pink), Yellow, true),
        (Some(Yellow), Yellow, false),
    ] {
        let edit = colour_edit(&yellow, last, pick);
        let note = edit.as_ref().and_then(|edit| edit.change.note.clone());
        assert_eq!(note, None, "the note stays as it is stored");
        let expected = changes.then(|| NoteEdit {
            id: "tea".into(),
            change: HighlightChange::color(pick),
        });
        assert_eq!(edit, expected, "{pick:?} after {last:?}");
    }
}

#[test]
fn the_export_menu_names_its_count_and_its_formats() {
    assert_eq!(export_heading(14), "Export 14 highlights");
    assert_eq!(export_heading(1), "Export 1 highlight");
    assert_eq!(export_item(ExportFormat::Markdown), "Markdown…");
    assert_eq!(export_item(ExportFormat::PlainText), "Plain text…");
}
