use super::*;

fn message(id: &str, args: &[(&str, &str)], part: bool) -> MessageName {
    MessageName {
        id: id.to_owned(),
        args: args
            .iter()
            .map(|(k, v)| ((*k).to_owned(), ArgValue::Text((*v).to_owned())))
            .collect(),
        part,
    }
}

fn pattern_in(language: &str, name: MessageName) -> Result<Pattern> {
    resolve(
        ryn_text::texts_of(language),
        &Name::Message(name),
        &BTreeMap::new(),
    )
}

fn pattern(name: MessageName) -> Result<Pattern> {
    pattern_in("en", name)
}

fn english() -> &'static Texts {
    ryn_text::texts_of("en")
}

#[test]
fn a_message_without_arguments_matches_its_whole_text() {
    let pattern = pattern(message("reader-text-larger", &[], false)).unwrap();
    assert!(pattern.matches("Larger text"));
    assert!(!pattern.matches("Larger text now"));
    assert!(!pattern.matches("Smaller text"));
}

#[test]
fn a_number_hole_takes_digits_and_no_ellipsis() {
    let pattern = pattern(message(
        "reader-page-line",
        &[("page", "#"), ("total", "#")],
        false,
    ))
    .unwrap();
    assert!(pattern.matches("p. 3 of 120"));
    assert!(!pattern.matches("p. 3 of …"));
    assert!(!pattern.matches("p.  of 120"));
}

#[test]
fn a_literal_argument_and_a_part_match() {
    let pattern = pattern(message(
        "reader-page-line",
        &[("page", "4"), ("total", "*")],
        true,
    ))
    .unwrap();
    assert!(pattern.matches("p. 4 of 120"));
    assert!(pattern.matches("Footer, p. 4 of …, chapter 1"));
    assert!(!pattern.matches("p. 5 of 120"));
}

#[test]
fn an_unknown_message_or_a_missing_argument_is_an_error() {
    assert!(pattern(message("no-such-message", &[], false)).is_err());
    assert!(pattern(message("reader-page-line", &[("page", "#")], false)).is_err());
}

#[test]
fn a_text_and_a_saved_value_resolve() {
    let mut saved = BTreeMap::new();
    saved.insert("page".to_owned(), "p. 6 of 40".to_owned());
    let text = Name::Text(crate::journey::TextName {
        text: "The Quiet Harbour".into(),
        part: true,
    });
    let pattern = resolve(english(), &text, &saved).unwrap();
    assert!(pattern.matches("The Quiet Harbour, Mara Ellison"));
    let saved_name = Name::Saved(crate::journey::SavedName {
        saved: "page".into(),
        part: false,
    });
    assert!(
        resolve(english(), &saved_name, &saved)
            .unwrap()
            .matches("p. 6 of 40")
    );
    assert!(
        !resolve(english(), &saved_name, &saved)
            .unwrap()
            .matches("Back, p. 6 of 40")
    );
    let part = Name::Saved(crate::journey::SavedName {
        saved: "page".into(),
        part: true,
    });
    assert!(
        resolve(english(), &part, &saved)
            .unwrap()
            .matches("Back, p. 6 of 40")
    );
    let missing = Name::Saved(crate::journey::SavedName {
        saved: "other".into(),
        part: false,
    });
    assert!(resolve(english(), &missing, &saved).is_err());
}

#[test]
fn any_of_two_messages_matches_each() {
    let any = Name::Any(crate::journey::AnyName {
        any: vec![
            Name::Message(message("reader-text", &[], false)),
            Name::Message(message("reader-text-tip", &[], false)),
        ],
    });
    let pattern = resolve(english(), &any, &BTreeMap::new()).unwrap();
    assert!(pattern.matches("Text"));
    assert!(pattern.matches("Text and layout"));
    assert!(!pattern.matches("Larger text"));
}

#[test]
fn a_number_hole_takes_each_plural_form() {
    let stars = pattern(message("book-menu-stars", &[("count", "#")], false)).unwrap();
    assert!(stars.matches("1 star"), "the form of one");
    assert!(stars.matches("4 stars"));
    let highlights = pattern(message("book-remove-highlights", &[("count", "#")], false)).unwrap();
    assert!(highlights.matches("1 highlight"));
    assert!(highlights.matches("1,204 highlights"), "grouped digits");
}

#[test]
fn a_number_hole_takes_the_grouped_digits_of_each_language() {
    let words = |language: &str| {
        pattern_in(
            language,
            message("book-words", &[("count", "#"), ("shown", "#")], false),
        )
        .unwrap()
    };
    for (language, n) in [
        ("en", 1_204_000),
        ("de", 1_204),
        ("fr", 1_204),
        ("ta", 1_234_567),
    ] {
        let shown = ryn_text::group_digits_in(language, n);
        let texts = ryn_text::texts_of(language);
        let text = texts.message_with(
            "book-words",
            &[
                ("count", ryn_text::Arg::from(n as f64)),
                ("shown", ryn_text::Arg::from(shown.clone())),
            ],
        );
        let found = words(language).captures(&text);
        assert!(found.is_some(), "{language}: {text:?}");
        let kept = found.unwrap();
        let number = kept.values().next().map(|v| number_of(v, language));
        assert_eq!(
            number,
            Some(Some(n as f64)),
            "{language}: {text:?} {kept:?}"
        );
    }
}

#[test]
fn a_name_argument_puts_one_message_into_another_and_keeps_its_holes() {
    let place = Name::Message(MessageName {
        id: "reader-spoken-place".into(),
        args: [
            ("pages".to_owned(), ArgValue::Text("*".into())),
            (
                "percent".to_owned(),
                ArgValue::Name(Box::new(Name::Message(message(
                    "shared-percent",
                    &[("percent", "#")],
                    false,
                )))),
            ),
        ]
        .into(),
        part: false,
    });
    let en = resolve(english(), &place, &BTreeMap::new()).unwrap();
    let kept = en.captures("Pages 11 to 12, 12%").unwrap();
    assert_eq!(kept["percent"], "12");
    assert_eq!(kept["pages"], "Pages 11 to 12");
    let de = resolve(ryn_text::texts_of("de"), &place, &BTreeMap::new()).unwrap();
    assert_eq!(de.captures("Seite 6, 7\u{a0}%").unwrap()["percent"], "7");
}

#[test]
fn the_shown_text_of_a_name_is_what_a_reader_expects() {
    let saved: BTreeMap<String, String> = [("page".to_owned(), "p. 11 of 84".to_owned())].into();
    let line = Name::Message(message(
        "reader-page-line",
        &[("page", "#"), ("total", "#")],
        false,
    ));
    assert_eq!(shown(english(), &line, &saved), "\"p. # of #\"");
    let saved_line = Name::Saved(crate::journey::SavedName {
        saved: "page".into(),
        part: false,
    });
    assert_eq!(
        shown(english(), &saved_line, &saved),
        "\"p. 11 of 84\" (saved \"page\")"
    );
}

#[test]
fn a_number_reads_as_its_language_writes_it() {
    assert_eq!(number_of("1,204", "en"), Some(1204.0));
    assert_eq!(number_of("1.204", "de"), Some(1204.0));
    assert_eq!(number_of("1\u{00A0}204", "fr"), Some(1204.0));
    assert_eq!(number_of("12.5", "en"), Some(12.5));
    assert_eq!(number_of("12,5", "de"), Some(12.5));
    assert_eq!(number_of("20", "ja"), Some(20.0));
    assert_eq!(number_of("p. 3", "en"), None);
}

#[test]
fn a_wrong_message_id_of_a_journey_fails_the_test_of_the_names() {
    let journey = crate::journey::Journey::parse(
        r#"{"id": "j", "about": "A test.", "steps": [{"name": "start", "start": {}},
        {"name": "x", "see": {"role": "button", "name": {"id": "reader-no-such-button"}}}]}"#,
    )
    .unwrap();
    let error = check_names(&[journey], "de").unwrap_err();
    assert_eq!(error, "j: de: no message \"reader-no-such-button\"");
}

#[test]
fn a_saved_value_of_one_journey_is_no_value_of_the_next_one() {
    let page = r##"{"role": "button", "name": {"id": "reader-page-line", "args": {"page": "#", "total": "#"}}, "save": "page"}"##;
    let journey = |id: &str, see: &str| {
        crate::journey::Journey::parse(&format!(
            r#"{{"id": "{id}", "about": "A test.", "steps": [{{"name": "start", "start": {{}}}}{see},
            {{"name": "key", "key": {{"keys": "right"}}, "errors": [{{"alert": {{"saved": "page"}}}}]}}]}}"#
        ))
        .unwrap()
    };
    let saves = journey("saves", &format!(r#", {{"name": "page", "see": {page}}}"#));
    assert_eq!(check_names(std::slice::from_ref(&saves), "en"), Ok(()));
    let error = check_names(&[saves, journey("no-value", "")], "en").unwrap_err();
    assert!(error.starts_with("no-value: en: "), "{error}");
}

#[test]
fn a_keys_name_is_the_label_of_the_shortcut_on_this_system() {
    let find: Name = serde_json::from_str(
        r#"{"any": [{"id": "reader-find"}, {"id": "reader-find-tip", "args": {"shortcut": {"keys": "⌘F"}}}]}"#,
    )
    .unwrap();
    let pattern = resolve(english(), &find, &BTreeMap::new()).unwrap();
    let keys = if cfg!(target_os = "macos") {
        "⌘F"
    } else {
        "Ctrl+F"
    };
    assert!(pattern.matches("Find"));
    assert!(pattern.matches(&format!("Find in this book {keys}")));
    for wrong in [
        "",
        "Find in this book",
        "Find in this book ",
        "Find in this book Ctrl+G",
        "Find in this book ⌘G",
        if cfg!(target_os = "macos") {
            "Find in this book Ctrl+F"
        } else {
            "Find in this book ⌘F"
        },
        "Search in the book",
    ] {
        assert!(!pattern.matches(wrong), "{wrong:?}");
    }
    assert_eq!(
        shown(english(), &find, &BTreeMap::new()),
        format!("\"Find\" or \"Find in this book {keys}\"")
    );
}

#[test]
fn a_fixed_number_beside_a_number_hole_stays_fixed() {
    let page = pattern(message(
        "reader-page-line",
        &[("page", "2"), ("total", "#")],
        false,
    ))
    .unwrap();
    assert!(page.matches("p. 2 of 261"));
    assert!(page.matches("p. 2 of 2"));
    assert!(!page.matches("p. 1 of 261"), "{page:?}");
    assert!(!page.matches("p. 3 of 3"), "{page:?}");
    let first = pattern(message(
        "reader-page-line",
        &[("page", "1"), ("total", "#")],
        false,
    ))
    .unwrap();
    assert!(first.matches("p. 1 of 261"));
    assert!(!first.matches("p. 2 of 261"), "{first:?}");
    assert_eq!(
        samples_beside("p. 2 of \u{F8F0}0\u{F8F1}"),
        [0, 1, 3, 5, 22, 1_000_000]
    );
    assert_eq!(samples_beside("1 and 0"), [2, 5, 22, 1_000_000]);
}

#[test]
fn a_saved_number_selects_the_plural_form_and_shows_as_it_was_saved() {
    let name: Name = serde_json::from_str(
        r#"{"id": "format-books", "args": {"count": {"saved": "books"}, "shown": {"saved": "books"}}}"#,
    )
    .unwrap();
    for (language, n) in [
        ("en", 1),
        ("en", 1_204),
        ("de", 1_204),
        ("pl", 1),
        ("pl", 2),
        ("pl", 5),
        ("pl", 1_204),
        ("pl", 1_205),
    ] {
        let texts = ryn_text::texts_of(language);
        let grouped = ryn_text::group_digits_in(language, n);
        let app = texts.message_with(
            "format-books",
            &[
                ("count", Arg::from(n as f64)),
                ("shown", Arg::from(grouped.clone())),
            ],
        );
        let saved: BTreeMap<String, String> = [("books".to_owned(), grouped.clone())].into();
        let pattern = resolve(texts, &name, &saved).unwrap();
        assert!(pattern.matches(&app), "{language}: {app:?} {pattern:?}");
        assert_eq!(pattern.choices.len(), 1, "{language}: {pattern:?}");
        let expected = shown(texts, &name, &saved).replace(" (saved books)", "");
        assert_eq!(expected, format!("\"{app}\""), "{language}");
    }
}

#[test]
fn a_saved_number_beside_a_number_hole_stays_fixed() {
    let name: Name = serde_json::from_str(
        r##"{"id": "reader-spoken-page-of", "args": {"page": {"saved": "page"}, "total": "#"}}"##,
    )
    .unwrap();
    let saved: BTreeMap<String, String> = [("page".to_owned(), "2".to_owned())].into();
    let pattern = resolve(english(), &name, &saved).unwrap();
    assert_eq!(pattern.captures("Page 2 of 261").unwrap()["total"], "261");
    assert!(pattern.matches("Page 2 of 2"));
    assert!(!pattern.matches("Page 3 of 261"), "{pattern:?}");
}

#[test]
fn a_fixed_number_shows_in_the_plural_form_that_the_pattern_takes() {
    let books = r#"{"id": "format-books", "args": {"count": "COUNT", "shown": "COUNT"}}"#;
    let tab = format!(
        r#"{{"id": "library-status-tab-spoken", "args": {{"label": "*", "books": {books}}}}}"#
    );
    for (language, count) in [("en", 1), ("en", 2), ("pl", 1), ("pl", 2), ("pl", 5)] {
        let texts = ryn_text::texts_of(language);
        let app = texts.message_with(
            "format-books",
            &[
                ("count", Arg::from(f64::from(count))),
                ("shown", Arg::from(count.to_string())),
            ],
        );
        let read = |json: &str| -> Name {
            serde_json::from_str(&json.replace("COUNT", &count.to_string())).unwrap()
        };
        let name = read(books);
        let saved = BTreeMap::new();
        assert!(resolve(texts, &name, &saved).unwrap().matches(&app));
        assert_eq!(
            shown(texts, &name, &saved),
            format!("\"{app}\""),
            "{language}"
        );
        let inside = shown(texts, &read(&tab), &saved);
        assert!(inside.contains(&app), "{language}: {inside} has no {app:?}");
    }
}
