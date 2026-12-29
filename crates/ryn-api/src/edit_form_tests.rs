use super::*;

#[test]
fn authors_match_by_the_start_of_each_word() {
    assert!(author_matches("Kalki Krishnamurthy", "Kal"));
    assert!(author_matches("Kalki Krishnamurthy", "krish"));
    assert!(author_matches("George Eliot", "Eliot, George"));
    assert!(author_matches("பொன்னியின் செல்வன்", "செல்"));
    assert!(!author_matches("George Eliot", "Geo Austen"));
    assert!(!author_matches("George Eliot", "  "));
}

#[test]
fn the_author_menu_lists_the_library_authors_then_a_new_author() {
    let library = vec![
        FacetValue {
            value: "Kalki Krishnamurthy".into(),
            count: 3,
        },
        FacetValue {
            value: "Kalidasa".into(),
            count: 1,
        },
        FacetValue {
            value: "George Eliot".into(),
            count: 5,
        },
    ];
    let choices = author_choices(&library, &[], "Kal", 6);
    assert_eq!(
        choices,
        [
            AuthorChoice::Library {
                name: "Kalki Krishnamurthy".into(),
                books: 3
            },
            AuthorChoice::Library {
                name: "Kalidasa".into(),
                books: 1
            },
            AuthorChoice::New("Kal".into()),
        ]
    );
    assert_eq!(
        choices[0].second_line().as_deref(),
        Some("3 books in this library")
    );
    assert_eq!(
        choices[1].second_line().as_deref(),
        Some("1 book in this library")
    );
    assert_eq!(choices[2].label(), "Add “Kal” as a new author");
    assert_eq!(choices[2].second_line(), None);
    let chosen = ["Kalki Krishnamurthy".to_owned()];
    assert_eq!(author_choices(&library, &chosen, "Kal", 6).len(), 2);
    assert_eq!(
        author_choices(&library, &[], "george eliot", 6),
        [AuthorChoice::Library {
            name: "George Eliot".into(),
            books: 5
        }]
    );
    assert!(author_choices(&library, &[], " ", 6).is_empty());
}

#[test]
fn the_author_with_the_typed_name_comes_first_also_with_fewer_books_than_the_others() {
    let mut library: Vec<FacetValue> = [
        "Lee Child",
        "Harper Lee",
        "Stan Lee",
        "Min Jin Lee",
        "Fonda Lee",
        "Yoon Ha Lee",
    ]
    .map(|name| FacetValue {
        value: name.into(),
        count: 2,
    })
    .into();
    library.push(FacetValue {
        value: "Lee".into(),
        count: 1,
    });
    for typed in ["Lee", "lee "] {
        let choices = author_choices(&library, &[], typed, 6);
        assert_eq!(choices[0].name(), "Lee", "{choices:?}");
        assert_eq!(choices.len(), 6);
    }
}

#[test]
fn names_are_added_once() {
    let mut list = vec!["Classics".to_owned()];
    assert!(add_name(&mut list, " Fiction "));
    assert!(!add_name(&mut list, "Classics"));
    assert!(!add_name(&mut list, "  "));
    assert_eq!(list, ["Classics", "Fiction"]);
}

#[test]
fn identifiers_have_labels() {
    assert_eq!(identifier_label("isbn"), "ISBN");
    assert_eq!(identifier_label("goodreads"), "Goodreads");
    assert_eq!(identifier_label("openlibrary_work"), "Open Library work");
    assert!(IDENTIFIERS.iter().all(|(s, _)| *s != "openlibrary_work"));
    assert_eq!(identifier_label("openlibrary"), "Open Library");
    assert_eq!(identifier_label("uri"), "Web address");
    assert!(IDENTIFIERS.iter().all(|(s, _)| *s != "uri"));
    assert_eq!(identifier_label("doi"), "doi");
}

#[test]
fn the_known_identifiers_show_first_and_the_uuid_does_not_show() {
    let identifiers = BTreeMap::from([
        ("uuid".to_owned(), "u".to_owned()),
        ("doi".to_owned(), "d".to_owned()),
        ("amazon".to_owned(), "a".to_owned()),
        ("isbn".to_owned(), "i".to_owned()),
    ]);
    let shown: Vec<String> = shown_identifiers(&identifiers)
        .into_iter()
        .map(|(scheme, _)| scheme)
        .collect();
    assert_eq!(shown, ["isbn", "amazon", "doi"]);
}

#[test]
fn an_estimate_of_the_pages_changes_only_to_another_count_or_to_a_typed_one() {
    let stored = EditValues {
        pages: "~1200".into(),
        ..EditValues::default()
    };
    for (typed, saved) in [
        ("~ 1,200", None),
        ("1200", Some(Some(1200))),
        ("~1300", Some(Some(1300))),
        ("", Some(None)),
    ] {
        let mut values = stored.clone();
        values.pages = typed.into();
        let edit = values.edit_over(&stored).unwrap();
        assert_eq!(edit.page_count, saved, "{typed:?}");
    }
}

#[test]
fn a_number_without_a_name_does_not_remove_a_series() {
    let values = |series: &str, number: &str| EditValues {
        series: series.into(),
        number: number.into(),
        ..EditValues::default()
    };
    let none = values("", "");
    for name in ["", " ", "\u{200B}"] {
        let edit = values(name, "2").edit_over(&none).unwrap();
        assert_eq!(edit, BookEdit::default(), "{name:?}");
    }
    assert!(values("", "two").edit_over(&none).is_err());
    let stored = values("Harbour", "3");
    for (name, number) in [("", "3"), ("", "2"), ("", ""), ("\u{200B}", "3")] {
        let edit = values(name, number).edit_over(&stored).unwrap();
        assert_eq!(edit.series, Some(None), "{name:?} {number:?}");
    }
}
