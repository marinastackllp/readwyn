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
fn a_new_colour_changes_only_the_colour_and_the_same_colour_changes_nothing() {
    let yellow = highlight(HighlightColor::Yellow);
    assert_eq!(colour_edit(&yellow, None, HighlightColor::Yellow), None);
    let edit = colour_edit(&yellow, None, HighlightColor::Pink).expect("an edit");
    assert_eq!(edit.id, "tea");
    assert_eq!(edit.change, HighlightChange::color(HighlightColor::Pink));
    assert_eq!(edit.change.note, None, "the note stays as it is stored");
}

#[test]
fn the_shown_colour_is_a_change_after_a_pick_of_another_colour() {
    let yellow = highlight(HighlightColor::Yellow);
    let back = |last| colour_edit(&yellow, Some(last), HighlightColor::Yellow);
    assert_eq!(
        back(HighlightColor::Pink),
        Some(NoteEdit::color("tea".into(), HighlightColor::Yellow))
    );
    assert_eq!(back(HighlightColor::Yellow), None);
}

#[test]
fn the_export_menu_names_its_count_and_its_formats() {
    assert_eq!(export_heading(14), "Export 14 highlights");
    assert_eq!(export_heading(1), "Export 1 highlight");
    assert_eq!(export_item(ExportFormat::Markdown), "Markdown…");
    assert_eq!(export_item(ExportFormat::PlainText), "Plain text…");
    let mut state = ViewState::default();
    assert_eq!(
        state.export_request(BookId(1), ExportFormat::Markdown),
        None
    );
    state.library.current = Some(LibraryId("home".into()));
    assert_eq!(
        state.export_request(BookId(1), ExportFormat::PlainText),
        Some(ExportRequest {
            library: LibraryId("home".into()),
            book: BookId(1),
            format: ExportFormat::PlainText,
            pages: None,
        })
    );
}

#[test]
fn the_first_row_of_the_tab_names_the_buttons_before_the_list() {
    let said = book_row_description(&highlight(HighlightColor::Yellow), 1, 2);
    assert!(
        said.ends_with("Shift+Tab goes to Open in Notebook, Export, and Copy all."),
        "{said}"
    );
    assert!(!said.contains("also exports"), "{said}");
}
