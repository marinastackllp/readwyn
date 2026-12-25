use super::*;

fn note(text: Option<&str>, replaces: &[Option<&str>]) -> WaitingNote {
    WaitingNote {
        library: LibraryId("lib".into()),
        book: BookId(7),
        highlight: Some("h".into()),
        text: text.map(str::to_owned),
        replaces: replaces
            .iter()
            .map(|note| note.map(str::to_owned))
            .collect(),
        drafts: Vec::new(),
        others: Vec::new(),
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
fn a_text_takes_the_place_of_its_draft_in_a_note_with_other_texts() {
    let mut typed = note(Some("typed"), &[None]);
    typed.drafts = vec!["first draft".into(), "draft".into()];
    let cases = [
        ("newer\n\ndraft", "newer\n\ntyped"),
        ("draft\n\nnewer", "typed\n\nnewer"),
        ("one\n\n\ndraft\n\n\ntwo", "one\n\n\ntyped\n\n\ntwo"),
        ("one\n\ndraft\n\n two", "one\n\ntyped\n\n two"),
        ("newer\n\nfirst draft", "newer\n\ntyped"),
        ("newer draft", "newer draft\n\ntyped"),
    ];
    for (stored, wanted) in cases {
        let wanted = HighlightChange::note(Some(wanted.into()));
        assert_eq!(typed.change_of(Some(stored)), Some(wanted), "{stored:?}");
    }
    typed.keep_later_save(Some("newer\n\ndraft"));
    let both = HighlightChange::note(Some("newer\n\ndraft\n\ntyped".into()));
    assert_eq!(typed.change_of(Some("newer\n\ndraft")), Some(both));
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

#[test]
fn a_waiting_review_replaces_only_a_review_that_the_user_replaced() {
    let review = |text| WaitingNote {
        highlight: None,
        ..note(text, &[None, Some(" old ")])
    };
    let cases = [
        (None, ReviewStep::Store),
        (Some("old"), ReviewStep::Store),
        (Some("typed"), ReviewStep::Done),
        (Some("newer"), ReviewStep::KeepBoth),
    ];
    for (stored, wanted) in cases {
        let typed = review(Some("typed \n"));
        assert_eq!(typed.review_step(stored), wanted, "{stored:?}");
    }
    assert_eq!(review(None).review_step(Some("old")), ReviewStep::Store);
    assert_eq!(review(None).review_step(Some("newer")), ReviewStep::Done);
    let mut typed = review(Some("typed"));
    typed.keep_later_save(Some("old\n"));
    assert_eq!(typed.review_step(Some("old")), ReviewStep::KeepBoth);
    typed.keep_later_save(Some("  "));
    assert_eq!(typed.review_step(None), ReviewStep::KeepBoth);
}

#[test]
fn a_shorter_text_and_a_removal_take_the_place_of_the_draft_in_a_note_with_other_texts() {
    const NOTE: &str = "newer\n\none\n\ntwo";
    let cases = [
        (Some("one"), NOTE, Some("newer\n\none")),
        (
            Some("one"),
            "one\n\nnewer\n\none\n\ntwo",
            Some("one\n\nnewer"),
        ),
        (Some("newer"), NOTE, Some("newer")),
        (Some("newer\n\none"), NOTE, Some("newer\n\nnewer\n\none")),
        (None, NOTE, Some("newer")),
        (None, "one\n\ntwo", None),
    ];
    for (text, stored, wanted) in cases {
        let mut typed = note(text, &[Some("old")]);
        typed.drafts = vec!["one".into(), "one\n\ntwo".into()];
        let wanted = HighlightChange::note(wanted.map(str::to_owned));
        let change = typed.change_of(Some(stored));
        assert_eq!(change, Some(wanted), "{text:?}, {stored:?}");
    }
    let longer = format!("{NOTE}\n\nmore");
    let mut typed = note(Some(&longer), &[Some("old")]);
    typed.drafts = vec!["one\n\ntwo".into()];
    let change = HighlightChange::note(Some(longer.clone()));
    assert_eq!(typed.change_of(Some(NOTE)), Some(change));
    let has_it = format!("{longer}\n\nlast");
    assert_eq!(typed.change_of(Some(&has_it)), None);
    let mut removal = note(None, &[Some("old")]);
    removal.drafts = vec![" ".into()];
    assert_eq!(removal.change_of(Some("newer\n\n \n\nmore")), None);
}

#[test]
fn a_shorter_text_and_a_removal_take_out_no_text_of_another_page_or_computer() {
    let cases = [
        // The note of the library before the draft, and the one now.
        ("newer", "newer\n\none\n\ntwo", Some("newer")),
        ("one", "one\n\ntwo\n\nnewer", None),
        ("newer\n\ntwo", "newest\n\none\n\ntwo", None),
        ("newer\n\ntwo ", "one\n\ntwo\n\ntwo", Some("two")),
        ("gone", "newer\n\none\n\ntwo", Some("newer")),
    ];
    for (before, stored, wanted) in cases {
        let mut removal = note(Some("one\n\ntwo"), &[Some("old")]);
        removal.keep_others(Some(before));
        removal.drafts = vec!["one\n\ntwo".into()];
        removal.text = None;
        let wanted = wanted.map(|note| HighlightChange::note(Some(note.into())));
        assert_eq!(removal.change_of(Some(stored)), wanted, "{before:?}");
    }
    let mut other_words = note(Some("typed"), &[None]);
    other_words.drafts = vec!["one".into()];
    other_words.add_others(["one"]);
    let both = HighlightChange::note(Some("newer\n\none\n\ntyped".into()));
    assert_eq!(other_words.change_of(Some("newer\n\none")), Some(both));
    let mut shorter = note(Some("one"), &[Some("old")]);
    shorter.drafts = vec!["one\n\ntwo".into()];
    shorter.keep_others(Some("old"));
    assert_eq!(shorter.others, [""; 0], "the user saw it");
    shorter.keep_others(Some("one\n\nnewer"));
    let kept = HighlightChange::note(Some("newer\n\none".into()));
    assert_eq!(shorter.change_of(Some("newer\n\none\n\ntwo")), Some(kept));
    shorter.add_others(["two"]);
    assert_eq!(shorter.change_of(Some("newer\n\none\n\ntwo")), None);
}
