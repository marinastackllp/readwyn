use super::*;

#[test]
fn a_highlight_change_names_only_its_fields_and_keeps_the_others() {
    let stored = (Some("Stored note.".to_owned()), HighlightColor::Yellow);
    let color = HighlightChange::color(HighlightColor::Pink);
    assert_eq!(
        color.applied(stored.0.clone(), stored.1),
        (Some("Stored note.".to_owned()), HighlightColor::Pink)
    );
    let note = HighlightChange::note(Some("New note.".into()));
    assert_eq!(
        note.applied(stored.0.clone(), stored.1),
        (Some("New note.".to_owned()), HighlightColor::Yellow)
    );
    let removed = HighlightChange::note(None);
    assert_eq!(
        removed.applied(stored.0.clone(), stored.1),
        (None, HighlightColor::Yellow)
    );
}

#[test]
fn a_highlight_change_keeps_a_removed_note_apart_from_a_kept_note_in_json() {
    for (change, json) in [
        (
            HighlightChange::color(HighlightColor::Blue),
            r#"{"color":"blue"}"#,
        ),
        (HighlightChange::note(Some("n".into())), r#"{"note":"n"}"#),
        (HighlightChange::note(None), r#"{"note":null}"#),
        (
            HighlightChange::both(None, HighlightColor::Green),
            r#"{"note":null,"color":"green"}"#,
        ),
    ] {
        assert_eq!(serde_json::to_string(&change).unwrap(), json);
        assert_eq!(
            serde_json::from_str::<HighlightChange>(json).unwrap(),
            change
        );
    }
}
