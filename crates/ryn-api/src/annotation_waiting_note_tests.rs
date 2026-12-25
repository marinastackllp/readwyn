use super::*;

fn note(text: Option<&str>, replaces: &[Option<&str>]) -> WaitingNote {
    WaitingNote {
        library: LibraryId("lib".into()),
        book: BookId(7),
        highlight: "h".into(),
        text: text.map(str::to_owned),
        replaces: replaces
            .iter()
            .map(|note| note.map(str::to_owned))
            .collect(),
    }
}

#[test]
fn a_waiting_text_replaces_only_a_note_that_the_user_saw() {
    let typed = note(Some("typed"), &[None, Some("old")]);
    let cases = [
        (None, Some("typed")),
        (Some("old"), Some("typed")),
        (Some("newer"), Some("newer\n\ntyped")),
        (Some("typed too"), Some("typed too\n\ntyped")),
    ];
    for (stored, wanted) in cases {
        let wanted = wanted.map(|text| HighlightChange::note(Some(text.into())));
        assert_eq!(typed.change_of(stored), wanted, "{stored:?}");
    }
    let over_a_removed_note = note(Some("typed"), &[Some("old")]).change_of(None);
    let alone = HighlightChange::note(Some("typed".into()));
    assert_eq!(over_a_removed_note, Some(alone));
}

#[test]
fn a_waiting_text_is_in_the_note_one_time() {
    let typed = note(Some("typed"), &[None]);
    for stored in [
        "typed",
        "newer\n\ntyped",
        "newer\n\ntyped\n\nmore",
        "typed\n\nmore",
    ] {
        assert_eq!(typed.change_of(Some(stored)), None, "{stored:?}");
    }
    let both = note(Some("newer\n\ntyped"), &[None]);
    let once = HighlightChange::note(Some("newer\n\ntyped".into()));
    assert_eq!(both.change_of(Some("newer")), Some(once));
    let shorter = note(Some("one"), &[Some("one\n\ntwo")]);
    let cut = HighlightChange::note(Some("one".into()));
    assert_eq!(shorter.change_of(Some("one\n\ntwo")), Some(cut));
}

#[test]
fn a_waiting_note_does_not_replace_a_note_that_the_user_saves_after_it() {
    let both = Some(HighlightChange::note(Some("old\n\ntyped".into())));
    for (text, wanted) in [(None, None), (Some("typed"), both)] {
        let mut waiting = note(text, &[None, Some("old")]);
        let before = waiting.clone();
        waiting.keep_later_save(Some("new"));
        waiting.keep_later_save(text);
        assert_eq!(waiting, before);
        waiting.keep_later_save(Some("old"));
        assert_eq!(waiting.change_of(Some("old")), wanted, "{text:?}");
    }
}

#[test]
fn a_waiting_removal_removes_only_a_note_that_the_user_saw() {
    let removal = note(None, &[Some("old")]);
    let removed = Some(HighlightChange::note(None));
    assert_eq!(removal.change_of(Some("old")), removed);
    assert_eq!(removal.change_of(Some("newer")), None);
    assert_eq!(removal.change_of(None), None);
}
