use super::*;

#[test]
fn a_highlight_change_names_only_its_fields_and_keeps_the_others() {
    let stored = (Some("Stored note.".to_owned()), HighlightColor::Yellow);
    let color = HighlightChange::color(HighlightColor::Pink);
    assert_eq!(
        color.applied(stored.0.clone(), stored.1),
        (Some("Stored note.".to_owned()), HighlightColor::Pink)
    );
    let note = HighlightChange::note(Some("New note.".into())).over(stored.0.as_deref());
    assert_eq!(
        note.applied(stored.0.clone(), stored.1),
        (Some("New note.".to_owned()), HighlightColor::Yellow)
    );
    let removed = HighlightChange::note(None).over(stored.0.as_deref());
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

#[test]
fn a_change_goes_below_a_note_that_the_user_did_not_see_and_never_joins_itself() {
    let change = HighlightChange::note(Some("typed".into())).over(Some("old"));
    let removal = HighlightChange::note(None).over(Some("old"));
    let after = |change: &HighlightChange, stored: Option<&str>| {
        change.note_after(stored.map(str::to_owned))
    };
    for (stored, typed, removed) in [
        (Some("old"), "typed", None),
        (None, "typed", None),
        (Some("newer"), "newer\n\ntyped", Some("newer")),
        (
            Some("newer\n\ntyped"),
            "newer\n\ntyped",
            Some("newer\n\ntyped"),
        ),
    ] {
        assert_eq!(after(&change, stored).as_deref(), Some(typed), "{stored:?}");
        assert_eq!(after(&removal, stored).as_deref(), removed, "{stored:?}");
    }
    let color = HighlightChange::color(HighlightColor::Pink);
    assert_eq!(after(&color, Some("newer")).as_deref(), Some("newer"));
}

#[test]
fn a_change_keeps_the_notes_that_the_user_saw_in_json() {
    let change = HighlightChange {
        joined: vec![("a\n\nb".into(), Some("a".into())), ("b".into(), None)],
        ..HighlightChange::note(Some("n".into()))
            .over(None)
            .over(Some("old"))
    };
    let json = r#"{"note":"n","replaces":[null,"old"],"joined":[["a\n\nb","a"],["b",null]]}"#;
    assert_eq!(serde_json::to_string(&change).unwrap(), json);
    let read: HighlightChange = serde_json::from_str(json).unwrap();
    assert_eq!(read, change);
}
