use super::*;
use crate::{AnnotationKind, HighlightColor};

fn note(book: u64, title: &str, quote: Option<&str>, text: &str) -> RefusedNote {
    let highlight = quote.map(|quote| Annotation {
        id: "h".to_owned(),
        source: "ryn".to_owned(),
        kind: AnnotationKind::Highlight,
        color: HighlightColor::Yellow,
        text: quote.to_owned(),
        note: Some(text.to_owned()),
        chapter_title: None,
        chapter_index: None,
        chapter_progress: 0.0,
        created: None,
        modified: None,
        context: None,
        anchor: None,
        location: None,
        page: None,
    });
    RefusedNote {
        id: text.to_owned(),
        server_id: "imac".to_owned(),
        server_name: "iMac".to_owned(),
        library: LibraryId("main".to_owned()),
        book: BookId(book),
        title: Some(title.to_owned()),
        text: text.to_owned(),
        highlight,
    }
}

#[test]
fn one_note_copies_as_its_highlight_does() {
    let quoted = note(1, "Walden", Some("Simplify."), "My plan.\nIn two lines.");
    assert_eq!(
        refused_notes_copy_text(&[quoted]),
        "“Simplify.”\n\nMy plan.\nIn two lines."
    );
    let alone = note(1, "Walden", None, "My plan.");
    assert_eq!(refused_notes_copy_text(&[alone]), "My plan.");
}

#[test]
fn more_notes_copy_below_the_title_of_each_book() {
    let notes = [
        note(1, "Walden", Some("Simplify."), "One."),
        note(1, "Walden", None, "Two."),
        note(2, "Emma", None, "Three."),
    ];
    assert_eq!(
        refused_notes_copy_text(&notes),
        "Walden\n\n“Simplify.”\n\nOne.\n\nTwo.\n\nEmma\n\nThree."
    );
}
