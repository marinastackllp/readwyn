use super::*;
use ryn_api::FacetValue;

fn preview(count: u32) -> SmartPreview {
    SmartPreview {
        count,
        books: Vec::new(),
    }
}

fn rule(field: SmartField, condition: SmartCondition, value: &str) -> SmartRule {
    SmartRule {
        field,
        condition,
        value: value.into(),
    }
}

fn form(name: &str, rules: Vec<SmartRule>) -> SmartForm {
    SmartForm {
        name: name.into(),
        rules: SmartRules {
            matching: SmartMatch::All,
            rules,
        },
        ..SmartForm::default()
    }
}

fn to_read() -> SmartRule {
    rule(SmartField::Status, SmartCondition::Is, "to-read")
}

fn facets() -> Facets {
    Facets {
        shelves: vec![FacetValue {
            value: "Victorian".into(),
            count: 3,
        }],
        smart_shelves: vec![SmartShelf {
            id: "a".into(),
            name: "Short reads".into(),
            ..SmartShelf::default()
        }],
        ..Facets::default()
    }
}

#[test]
fn an_empty_name_or_no_rule_keeps_the_button_off() {
    let facets = facets();
    for (name, rules, saves) in [
        ("", vec![to_read()], false),
        ("   ", vec![to_read()], false),
        ("Soon", vec![], false),
        ("Soon", vec![to_read()], true),
    ] {
        let mut sheet = form(name, rules);
        let case = format!("{name:?}, {} rules", sheet.rules.rules.len());
        assert_eq!(sheet.can_save(&facets), saves, "{case}");
        let request = sheet.save_request(LibraryId("main".into()), &facets);
        assert_eq!(request.is_some(), saves, "{case}");
    }
}

#[test]
fn a_rule_that_is_not_complete_keeps_the_button_off() {
    let facets = facets();
    let mut sheet = form("Soon", vec![to_read()]);
    sheet.add_rule();
    assert!(!sheet.can_save(&facets));
    sheet.set_value(1, "read");
    assert!(sheet.can_save(&facets));
}

#[test]
fn a_name_that_a_shelf_has_shows_and_keeps_the_button_off() {
    let mut facets = facets();
    let taken = form("victorian", vec![to_read()]);
    assert!(taken.name_taken(&facets));
    assert!(!taken.can_save(&facets));
    assert!(form(" SHORT READS", vec![]).name_taken(&facets));
    assert!(!form("", vec![]).name_taken(&facets));
    let own = SmartForm::of_shelf(&facets.smart_shelves[0]);
    assert!(!own.name_taken(&facets));

    for stored in ["Cafe\u{301}", "\u{1f469}\u{200d}\u{1f4bb} Work"] {
        facets.smart_shelves[0].name = stored.into();
        assert!(form(stored, vec![]).name_taken(&facets), "{stored:?}");
    }
}

#[test]
fn a_newer_answer_wins_over_an_older_one() {
    let mut sheet = form("Soon", vec![to_read()]);
    let (first, _) = sheet.ask().unwrap();
    let (second, _) = sheet.ask().unwrap();
    sheet.answer(second, Some(preview(7)));
    assert_eq!(sheet.panel().title, "7 books match");
    sheet.answer(first, Some(preview(99)));
    assert_eq!(sheet.panel().title, "7 books match");
    assert!(!sheet.is_current(first));
}

#[test]
fn a_late_answer_of_a_closed_sheet_does_not_show_in_the_next_sheet() {
    let mut library = LibraryState::default();
    let mut closed = library.open_smart_sheet(form("Soon", vec![to_read()]));
    let mut open = library.open_smart_sheet(form("Later", vec![to_read()]));
    let (late, _) = closed.ask().unwrap();
    let (asked, _) = open.ask().unwrap();
    assert!(!open.is_current(late));
    open.answer(late, Some(preview(99)));
    assert_eq!(open.panel().title, "Counting…");
    open.answer(asked, Some(preview(3)));
    open.answer(late, Some(preview(99)));
    assert_eq!(open.panel().title, "3 books match");
}

#[test]
fn the_panel_keeps_the_last_count_while_a_new_one_is_on_the_way() {
    let mut sheet = form("Soon", vec![to_read()]);
    let (first, _) = sheet.ask().unwrap();
    assert_eq!(sheet.panel().title, "Counting…");
    sheet.answer(first, Some(preview(1)));
    assert_eq!(sheet.panel().title, "1 book matches");
    sheet.ask();
    assert_eq!(sheet.panel().title, "1 book matches");

    sheet.set_value(0, "");
    assert!(sheet.ask().is_none());
    sheet.set_value(0, "read");
    sheet.ask();
    assert_eq!(sheet.panel().title, "Counting…", "no rule counted before");
}

#[test]
fn a_rule_that_is_not_complete_does_not_count_yet() {
    let mut sheet = form("Soon", vec![to_read()]);
    sheet.add_rule();
    let (asked, rules) = sheet.ask().unwrap();
    assert_eq!(rules.rules, [to_read()]);
    sheet.answer(asked, Some(preview(124)));
    let panel = sheet.panel();
    assert_eq!(panel.title, "124 books match");
    assert_eq!(
        panel.line.as_deref(),
        Some("One rule is not complete. It does not count yet.")
    );
    sheet.add_rule();
    assert_eq!(
        sheet.panel().line.as_deref(),
        Some("2 rules are not complete. They do not count yet.")
    );
}

#[test]
fn the_panel_says_what_no_rule_and_no_match_mean() {
    let mut sheet = SmartForm::default();
    assert!(sheet.ask().is_none());
    assert_eq!(sheet.panel().title, "No rules yet");
    assert_eq!(
        sheet.panel().line.as_deref(),
        Some("Add a rule to see which books match.")
    );
    sheet.add_rule();
    assert!(sheet.ask().is_none());
    assert_eq!(sheet.panel().title, "No rule is complete yet");
    sheet.set_value(0, "to-read");
    let (asked, _) = sheet.ask().unwrap();
    sheet.answer(asked, Some(preview(0)));
    assert_eq!(sheet.panel().title, "No books match");
    assert_eq!(
        sheet.panel().line.as_deref(),
        Some("A book joins this shelf as soon as it matches.")
    );
    sheet.answer(asked, None);
    assert_eq!(sheet.panel().title, "The books can’t be counted now.");
}

#[test]
fn the_line_of_finishing_shows_only_if_it_is_true() {
    let mut sheet = form("Soon", vec![to_read()]);
    let (asked, _) = sheet.ask().unwrap();
    sheet.answer(asked, Some(preview(3)));
    assert_eq!(
        sheet.panel().line.as_deref(),
        Some("Finish one, and it leaves this shelf.")
    );
    let mut pages = form(
        "Thin",
        vec![rule(SmartField::Pages, SmartCondition::IsUnder, "300")],
    );
    let (asked, _) = pages.ask().unwrap();
    pages.answer(asked, Some(preview(3)));
    assert_eq!(pages.panel().line, None);
}

#[test]
fn a_rule_of_a_newer_app_says_why_a_shelf_is_empty_and_can_stay() {
    let mut sheet = form(
        "Soon",
        vec![
            to_read(),
            rule(SmartField::Other("mood".into()), SmartCondition::Is, "calm"),
        ],
    );
    assert!(sheet.can_save(&facets()));
    let (asked, rules) = sheet.ask().unwrap();
    assert_eq!(rules.rules.len(), 2);
    sheet.answer(asked, Some(preview(0)));
    assert_eq!(
        sheet.panel().line.as_deref(),
        Some(if ryn_text::SYSTEM == "mac" {
            "This shelf needs every rule, and this Mac cannot read one of them. Update Readwyn, or change the rule."
        } else {
            "This shelf needs every rule, and this computer cannot read one of them. Update Readwyn, or change the rule."
        })
    );
}

#[test]
fn a_new_field_clears_the_rule_and_a_new_condition_keeps_a_value_of_its_kind() {
    let mut sheet = form("Soon", vec![to_read()]);
    sheet.set_field(0, SmartField::Status);
    assert_eq!(sheet.rules.rules[0].value, "to-read");
    sheet.set_field(0, SmartField::LastRead);
    assert_eq!(
        sheet.rules.rules[0],
        rule(SmartField::LastRead, SmartCondition::InLastDays, "")
    );
    sheet.set_value(0, "30");
    sheet.set_condition(0, SmartCondition::NotInLastDays);
    assert_eq!(sheet.rules.rules[0].value, "30");
    sheet.set_condition(0, SmartCondition::Never);
    assert_eq!(sheet.rules.rules[0].value, "");
    assert_eq!(sheet.rules.rules[0].state(), RuleState::Complete);
}

#[test]
fn the_value_menus_name_their_choices() {
    let facets = Facets {
        languages: vec![FacetValue {
            value: "fra".into(),
            count: 1,
        }],
        ..facets()
    };
    let of = |field, value: &str| {
        let one = rule(field, SmartCondition::Is, value);
        chosen_label(&one, &facets)
    };
    assert_eq!(
        of(SmartField::Status, "to-read").as_deref(),
        Some("To read")
    );
    assert_eq!(
        of(SmartField::Status, NO_STATUS).as_deref(),
        Some("No status")
    );
    assert_eq!(of(SmartField::Language, "fra").as_deref(), Some("Français"));
    assert_eq!(of(SmartField::Rating, "14").as_deref(), Some("3½ stars"));
    assert_eq!(of(SmartField::Rating, "15").as_deref(), Some("3¾ stars"));
    assert_eq!(of(SmartField::Format, "epub").as_deref(), Some("EPUB"));
    assert_eq!(of(SmartField::Shelf, "Gone").as_deref(), Some("Gone"));
    assert_eq!(of(SmartField::Status, ""), None);
    let shelf = rule(SmartField::Shelf, SmartCondition::Is, "");
    let shelves = choices(&shelf, &facets);
    assert_eq!(shelves, [("Victorian".to_owned(), "Victorian".to_owned())]);
}

#[test]
fn the_menu_of_a_rating_has_each_half_star() {
    let rating = rule(SmartField::Rating, SmartCondition::Is, "");
    let stars: Vec<String> = choices(&rating, &facets())
        .into_iter()
        .map(|(_, label)| label)
        .collect();
    assert_eq!(
        stars,
        [
            "½ star",
            "1 star",
            "1½ stars",
            "2 stars",
            "2½ stars",
            "3 stars",
            "3½ stars",
            "4 stars",
            "4½ stars",
            "5 stars",
        ]
    );
}

#[test]
fn a_rule_without_a_value_says_what_to_give() {
    for (field, condition, words) in [
        (SmartField::Status, SmartCondition::Is, "Choose a status"),
        (
            SmartField::Language,
            SmartCondition::Is,
            "Choose a language",
        ),
        (SmartField::Genre, SmartCondition::Is, "Choose a genre"),
        (SmartField::Rating, SmartCondition::Is, "Choose a rating"),
        (SmartField::Shelf, SmartCondition::Is, "Choose a shelf"),
        (SmartField::Format, SmartCondition::Is, "Choose a format"),
        (SmartField::Author, SmartCondition::Contains, "A name"),
        (SmartField::Tag, SmartCondition::Is, "A tag"),
        (SmartField::Series, SmartCondition::Is, "A series"),
        (
            SmartField::Pages,
            SmartCondition::IsUnder,
            "Number of pages",
        ),
        (SmartField::LastRead, SmartCondition::InLastDays, "Number"),
    ] {
        let empty = rule(field, condition, "");
        assert_eq!(placeholder(&empty), words, "{:?}", empty.field);
    }
}

#[test]
fn the_save_request_has_the_id_the_name_and_the_rules_of_the_form() {
    let library = LibraryId("main".into());
    let mut sheet = form("Soon", vec![to_read()]);
    sheet.id = Some("b".to_owned());
    assert_eq!(
        sheet.save_request(library.clone(), &facets()),
        Some(SmartSaveRequest {
            library,
            id: Some("b".to_owned()),
            name: "Soon".to_owned(),
            rules: sheet.rules.clone(),
            sheet: 0,
        })
    );
}

#[test]
fn only_a_stored_shelf_makes_a_delete_request() {
    let library = LibraryId("main".into());
    assert_eq!(form("Soon", vec![]).delete_request(library.clone()), None);
    let shelf = SmartForm::of_shelf(&facets().smart_shelves[0]);
    assert_eq!(
        shelf.delete_request(library.clone()),
        Some(SmartDeleteRequest {
            library,
            id: "a".to_owned(),
            sheet: 0,
        })
    );
}

fn saved(id: &str) -> SmartShelf {
    SmartShelf {
        id: id.into(),
        ..SmartShelf::default()
    }
}

#[test]
fn a_new_shelf_shows_its_books_of_every_status() {
    let mut library = LibraryState::default();
    let to_read = Some(ryn_api::StatusFilter::Is(ryn_api::ReadingStatus::ToRead));
    library.set_status_tab(to_read);
    library.apply_save_smart_shelf(&saved("new"), true);
    assert!(library.facet_active(FacetKind::SmartShelf, "new"));
    assert!(library.status_tab_on(None));

    library.set_status_tab(to_read);
    library.apply_save_smart_shelf(&saved("new"), false);
    assert!(library.status_tab_on(to_read));
}

#[test]
fn a_saved_shelf_keeps_the_filter() {
    let mut library = LibraryState::default();
    library.apply_save_smart_shelf(&saved("old"), false);
    assert!(!library.facet_active(FacetKind::SmartShelf, "old"));

    library.toggle_facet(FacetKind::SmartShelf, "old");
    library.apply_save_smart_shelf(&saved("old"), false);
    assert!(library.facet_active(FacetKind::SmartShelf, "old"));
}

#[test]
fn a_deleted_shelf_leaves_the_filter() {
    let mut library = LibraryState::default();
    library.toggle_facet(FacetKind::SmartShelf, "gone");
    library.toggle_facet(FacetKind::SmartShelf, "stays");
    library.apply_delete_smart_shelf("gone");
    assert!(!library.facet_active(FacetKind::SmartShelf, "gone"));
    library.apply_delete_smart_shelf("not chosen");
    assert_eq!(library.query.filter.smart_shelves, ["stays"]);
}

#[test]
fn a_form_takes_32_rules() {
    let mut sheet = form("Soon", Vec::new());
    for _ in 0..32 {
        assert!(sheet.can_add_rule());
        assert!(sheet.add_rule());
    }
    assert!(!sheet.can_add_rule());
    assert!(!sheet.add_rule());
    assert_eq!(sheet.rules.rules.len(), 32);
}

#[test]
fn a_rule_goes_by_its_index() {
    let mut sheet = form(
        "Soon",
        vec![to_read(), rule(SmartField::Tag, SmartCondition::Is, "x")],
    );
    assert!(!sheet.remove_rule(2));
    assert!(sheet.remove_rule(0));
    assert_eq!(
        sheet.rules.rules,
        vec![rule(SmartField::Tag, SmartCondition::Is, "x")]
    );
}

#[test]
fn the_delete_alert_names_the_stored_shelf_and_counts_its_books() {
    let mut facets = facets();
    let mut sheet = SmartForm::of_shelf(&facets.smart_shelves[0]);
    sheet.name = "Typed".into();
    let alert = sheet.delete_alert(&facets);
    assert_eq!(alert.title, "Delete “Short reads”?");
    let place = if ryn_text::SYSTEM == "mac" {
        "Mac"
    } else {
        "computer"
    };
    assert_eq!(
        alert.message,
        format!(
            "Your books stay in your library. Only this shelf goes, on every {place}. This can’t be undone."
        )
    );
    facets.smart_shelves[0].count = 1;
    assert!(
        sheet
            .delete_alert(&facets)
            .message
            .starts_with("The book stays in your library. ")
    );
    facets.smart_shelves[0].count = 1200;
    assert!(
        sheet
            .delete_alert(&facets)
            .message
            .starts_with("The 1,200 books stay in your library. ")
    );
    facets.smart_shelves.clear();
    assert_eq!(sheet.delete_alert(&facets).title, "Delete “Typed”?");
}

#[test]
fn a_save_makes_a_shelf_only_if_the_sheet_was_a_new_shelf_when_it_saved() {
    let library = LibraryId("main".into());
    let mut new = form("Soon", vec![to_read()]);
    let request = new.save_request(library.clone(), &facets());
    assert!(request.is_some_and(|r| r.makes_shelf()));
    let mut own = SmartForm::of_shelf(&facets().smart_shelves[0]);
    own.name = "Soon".into();
    own.rules = new.rules.clone();
    let request = own.save_request(library, &facets());
    assert!(request.is_some_and(|r| !r.makes_shelf()));
}

#[test]
fn a_reply_closes_only_the_sheet_that_asked() {
    let mut library = LibraryState::default();
    let mut first = library.open_smart_sheet(form("Soon", vec![to_read()]));
    let request = first
        .save_request(LibraryId("main".into()), &facets())
        .expect("the form can be saved");
    assert!(answers_sheet(Some(&first), request.sheet));
    assert!(!answers_sheet(None, request.sheet));
    let second = library.open_smart_sheet(SmartForm::default());
    assert!(!answers_sheet(Some(&second), request.sheet));
    let delete = SmartForm::of_shelf(&facets().smart_shelves[0]);
    let delete = library.open_smart_sheet(delete);
    let removal = delete
        .delete_request(LibraryId("main".into()))
        .expect("the shelf is stored");
    assert!(answers_sheet(Some(&delete), removal.sheet));
    assert!(!answers_sheet(Some(&second), removal.sheet));
}

#[test]
fn the_panel_waits_from_a_question_until_its_answer() {
    let mut sheet = form("Soon", vec![to_read()]);
    assert!(!sheet.waits(), "no question yet");
    let (first, _) = sheet.ask().unwrap();
    assert!(sheet.waits());
    let (second, _) = sheet.ask().unwrap();
    sheet.answer(first, Some(preview(99)));
    assert!(
        sheet.waits(),
        "an answer of an earlier question does not end the wait"
    );
    sheet.answer(second, Some(preview(7)));
    assert!(!sheet.waits());
    let mut open = SmartForm::default();
    open.add_rule();
    assert!(open.ask().is_none());
    assert!(!open.waits());
}

#[test]
fn a_value_of_a_synced_rule_shows_no_hidden_character() {
    for field in [SmartField::Shelf, SmartField::Language] {
        let synced = rule(field, SmartCondition::Is, "Vic\u{202e}torian");
        assert_eq!(
            chosen_label(&synced, &facets()).as_deref(),
            Some("Victorian")
        );
    }
}
