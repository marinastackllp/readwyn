use super::*;

fn note(text: Option<&str>, replaces: &[Option<&str>]) -> WaitingNote {
    WaitingNote {
        computer: Computer::default(),
        library: LibraryId("lib".into()),
        book: BookId(7),
        highlight: Some("h".into()),
        text: text.map(str::to_owned),
        replaces: replaces
            .iter()
            .map(|note| note.map(str::to_owned))
            .collect(),
        joined: Vec::new(),
    }
}

impl WaitingNote {
    fn gives(&self, stored: Option<&str>) -> Option<HighlightChange> {
        let change = self.change_of(stored)?;
        let note = change.note_after(stored.map(str::to_owned));
        Some(HighlightChange::note(note))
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
        assert_eq!(typed.gives(stored), wanted, "{stored:?}");
    }
    let over_a_removed_note = note(Some("typed"), &[Some("old")]).gives(None);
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
        assert_eq!(typed.gives(Some(stored)), None, "{stored:?}");
    }
    let both = note(Some("newer\n\ntyped"), &[None]);
    let once = HighlightChange::note(Some("newer\n\ntyped".into()));
    assert_eq!(both.gives(Some("newer")), Some(once));
    let shorter = note(Some("one"), &[Some("one\n\ntwo")]);
    let cut = HighlightChange::note(Some("one".into()));
    assert_eq!(shorter.gives(Some("one\n\ntwo")), Some(cut));
}

/// `left` is the note that the app left, and `new` the one that the text makes of it.
fn joined(text: Option<&str>, left: &str, new: Option<&str>) -> WaitingNote {
    let mut typed = note(text, &[Some("old")]);
    typed.joined = vec![
        ("another state".into(), None),
        (left.into(), new.map(str::to_owned)),
    ];
    typed
}

#[test]
fn a_text_takes_the_place_of_its_draft_in_a_note_with_other_texts() {
    let cases = [
        ("newer\n\ndraft", "newer\n\ntyped"),
        ("draft\n\nnewer", "typed\n\nnewer"),
        ("one\n\n\ndraft\n\n\ntwo", "one\n\n\ntyped\n\n\ntwo"),
        ("one\n\ndraft\n\n two", "one\n\ntyped\n\n two"),
        ("newer\n\nfirst draft", "newer\n\ntyped"),
        ("newer draft", "newer draft\n\ntyped"),
    ];
    for (left, new) in cases {
        let mut typed = joined(Some("typed"), left, Some(new));
        let wanted = HighlightChange::note(Some(new.into()));
        assert_eq!(typed.gives(Some(left)), Some(wanted), "{left:?}");
        for later in [format!("{left}\n\nlater"), format!("later\n\n{left}")] {
            let both = HighlightChange::note(Some(format!("{later}\n\ntyped")));
            assert_eq!(typed.gives(Some(&later)), Some(both), "{later:?}");
        }
        typed.keep_later_save(Some(left));
        let both = HighlightChange::note(Some(format!("{left}\n\ntyped")));
        assert_eq!(typed.gives(Some(left)), Some(both), "a later save");
    }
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
        assert_eq!(waiting.gives(Some("old")), wanted, "{text:?}");
    }
}

#[test]
fn a_waiting_removal_removes_only_a_note_that_the_user_saw() {
    let removal = note(None, &[Some("old")]);
    let removed = Some(HighlightChange::note(None));
    assert_eq!(removal.gives(Some("old")), removed);
    assert_eq!(removal.gives(Some("newer")), None);
    assert_eq!(removal.gives(None), None);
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
    let has_it = Some("newer\n\ntyped\n\nmore");
    assert_eq!(review(Some(" typed")).review_step(has_it), ReviewStep::Done);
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
        (Some("newer\n\none"), NOTE, Some("newer\n\none")),
        (None, NOTE, Some("newer")),
        (None, "one\n\ntwo", None),
    ];
    for (text, left, new) in cases {
        let typed = joined(text, left, new);
        let wanted = HighlightChange::note(new.map(str::to_owned));
        let change = typed.gives(Some(left));
        assert_eq!(change, Some(wanted), "{text:?}, {left:?}");
    }
    let same = joined(None, NOTE, Some(NOTE));
    assert_eq!(same.gives(Some(NOTE)), None);
}

#[test]
fn a_shorter_text_and_a_removal_take_out_no_text_of_another_page_or_computer() {
    for later in [
        "newest\n\none\n\ntwo",
        "one\n\ntwo\n\nnewer",
        "one\n\ntwo",
        "newer\n\none\n\ntwo\n",
    ] {
        for text in [Some("one"), None] {
            let typed = joined(text, "newer\n\none\n\ntwo", Some("newer"));
            assert_eq!(typed.gives(Some(later)), None, "{text:?}, {later:?}");
        }
    }
}

#[test]
fn joined_notes_have_each_text_one_time() {
    let cases = [
        (None, None, None),
        (Some("one"), None, Some("one")),
        (None, Some("one"), Some("one")),
        (Some("one"), Some("two"), Some("one\n\ntwo")),
        (Some("one\n\ntwo"), Some("two"), Some("one\n\ntwo")),
        (Some("two"), Some("one\n\ntwo"), Some("one\n\ntwo")),
        (Some("one two"), Some("two"), Some("one two\n\ntwo")),
    ];
    for (note, text, wanted) in cases {
        assert_eq!(
            join_notes(note, text).as_deref(),
            wanted,
            "{note:?}, {text:?}"
        );
    }
}

#[test]
fn a_review_names_its_first_one_and_the_newest_ones_that_a_call_has_room_for() {
    let long = |letter: &str| Some(letter.repeat(crate::MAX_REVIEW / 2));
    let all = vec![
        Some("saved".to_owned()),
        None,
        long("a"),
        long("b"),
        long("c"),
    ];
    let mut review = WaitingNote {
        highlight: None,
        replaces: all.clone(),
        ..note(Some("typed"), &[])
    };
    review.limit_replaces();
    assert_eq!(review.replaces, [&all[..1], &all[3..]].concat());
    let once = review.clone();
    review.limit_replaces();
    assert_eq!(review, once);
    review.replaces.clear();
    review.limit_replaces();
    assert_eq!(review.replaces, []);
}

fn review_for(computer: &Computer, text: &str, replaces: &[Option<&str>]) -> WaitingNote {
    WaitingNote {
        computer: computer.clone(),
        highlight: None,
        ..note(Some(text), replaces)
    }
}

#[test]
fn a_review_for_one_computer_replaces_none_for_another_one() {
    let [this, laptop] = [None, Some("laptop".to_owned())].map(Computer::with_server);
    let newer = review_for(&laptop, "two", &[Some("one")]);
    assert!(newer.is_over(&review_for(&laptop, "one", &[])));
    assert!(!newer.is_over(&review_for(&this, "one", &[])));
    assert!(!newer.has_text_of(&review_for(&this, "two", &[])));
}

#[test]
fn a_note_in_the_file_names_its_computer() {
    let another = Computer::with_server(Some("laptop".into()));
    for (computer, written) in [
        (Computer::default(), serde_json::Value::Null),
        (another, "laptop".into()),
    ] {
        let note = review_for(&computer, "typed", &[]);
        let json = serde_json::to_value(&note).unwrap();
        assert_eq!(json["computer"], written);
        assert_eq!(serde_json::from_value::<WaitingNote>(json).unwrap(), note);
    }
}
