use super::*;
use crate::HighlightColor;

fn highlight() -> Annotation {
    Annotation {
        id: "h1".into(),
        source: crate::SOURCE_MAC.into(),
        kind: AnnotationKind::Highlight,
        color: HighlightColor::Yellow,
        text: "The beauty of the house".into(),
        note: None,
        chapter_title: None,
        chapter_index: Some(0),
        chapter_progress: 0.0,
        created: None,
        modified: None,
        context: None,
        anchor: None,
        location: None,
        page: None,
    }
}

#[test]
fn a_queued_note_makes_the_highlight_a_note_until_the_note_goes() {
    let mut annotations = vec![highlight()];
    let mut change = |change: HighlightChange| {
        let queued = Queued::Update {
            library: LibraryId("home".into()),
            book: BookId(1),
            id: "h1".into(),
            change,
        };
        queued.apply_to_highlights(&mut annotations);
        annotations[0].kind
    };
    let note = |text: &str| HighlightChange::note(Some(text.into()));
    assert_eq!(change(note("A note.")), AnnotationKind::Note);
    assert_eq!(
        change(HighlightChange::color(HighlightColor::Pink)),
        AnnotationKind::Note
    );
    assert_eq!(
        change(HighlightChange::note(None).over(Some("A note."))),
        AnnotationKind::Highlight
    );
    assert_eq!(change(note("A note.")), AnnotationKind::Note);
    assert_eq!(
        change(note("  ").over(Some("A note."))),
        AnnotationKind::Highlight
    );
}
