use crate::common;

use common::*;
use gpui::accesskit::{Role, Toggled};
use gpui::{TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::window::Menu;
use ryn_view::smart::{PREVIEW_DELAY, SmartForm};
use ryn_view::state::FacetKind;

pub fn short_reads() -> SmartShelf {
    SmartShelf {
        id: "a".into(),
        name: "Short unread books".into(),
        rules: SmartRules {
            matching: SmartMatch::All,
            rules: vec![SmartRule {
                field: SmartField::Status,
                condition: SmartCondition::Is,
                value: "to-read".into(),
            }],
        },
        count: 23,
    }
}

pub fn library() -> Fake {
    let mut fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    fake.facets.shelves = vec![value("Victorian", 18)];
    fake.facets.smart_shelves = vec![short_reads()];
    fake.smart_preview = SmartPreview {
        count: 23,
        books: vec![row(1, "Middlemarch", &["George Eliot"])],
    };
    fake
}

fn wait_for_the_count(vcx: &mut VisualTestContext) {
    vcx.executor().advance_clock(PREVIEW_DELAY);
    settle(vcx);
}

#[test]
fn the_shelf_section_has_the_smart_shelf_its_pencil_and_new_smart_shelf() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, library(), Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Filter, cx));
    assert!(vcx.debug_bounds("filter-new-smart-shelf").is_some());
    assert!(vcx.debug_bounds("smart-pencil a").is_some());
    assert!(vcx.debug_bounds("filter-count a").is_some());
    update(&view, vcx, |v, _, cx| {
        v.toggle_facet(FacetKind::SmartShelf, "a", cx)
    });
    assert!(vcx.debug_bounds("filter-chips").is_some());
    update(&view, vcx, |v, _, _| {
        assert_eq!(v.state.library.query.filter.smart_shelves, ["a"]);
        assert_eq!(
            v.state.library.filter_chips()[0].label,
            "Shelf: Short unread books"
        );
    });
}

#[test]
fn a_guest_sees_each_shelf_and_no_action() {
    let mut cx = TestAppContext::single();
    let mut fake = library();
    fake.connection.target = Target::AnotherMac {
        address: "192.168.1.20:7313".into(),
    };
    fake.connection.level = Some(Level::Guest);
    fake.connection.state = LinkState::Connected;
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Filter, cx));
    assert!(vcx.debug_bounds("filter-count a").is_some());
    assert!(vcx.debug_bounds("filter-count Victorian").is_some());
    for action in [
        "filter-new-smart-shelf",
        "smart-pencil a",
        "shelf-pencil Victorian",
    ] {
        assert!(vcx.debug_bounds(action).is_none(), "{action}");
    }
}

#[test]
fn a_library_without_shelves_keeps_the_section_for_new_smart_shelf() {
    let mut cx = TestAppContext::single();
    let fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Filter, cx));
    assert!(vcx.debug_bounds("filter-new-smart-shelf").is_some());
}

#[test]
fn the_sheet_opens_without_a_rule_and_create_stays_off() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, library(), Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| {
        v.toggle_menu(Menu::Filter, cx);
        v.new_smart_shelf(cx);
    });
    let sheet = bounds(vcx, "smart-sheet");
    assert_eq!(f(sheet.size.width), 640.);
    assert_eq!(f(sheet.top()), 52.);
    update(&view, vcx, |v, _, _| {
        assert_eq!(v.desk.menu, None, "the Filter panel closes");
        let form = v.smart_form().unwrap();
        assert!(!form.can_save(&v.state.library.facets));
        assert_eq!(form.panel().title, "No rules yet");
    });
    assert!(vcx.debug_bounds("smart-panel").is_some());
    assert!(vcx.debug_bounds("smart-rule 0").is_none());
}

#[test]
fn a_rule_has_the_columns_of_the_board() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, library());
    update(&view, vcx, |v, _, cx| {
        v.edit_smart_shelf(&short_reads(), cx);
    });
    wait_for_the_count(vcx);
    let sheet = bounds(vcx, "smart-sheet");
    let rule = bounds(vcx, "smart-rule 0");
    assert_eq!(f(rule.left()), f(sheet.left()) + 24.);
    assert_eq!(f(rule.size.width), 592.);
    assert_eq!(f(rule.size.height), 32.);
    let nodes = tree(vcx);
    let columns = [
        ("Rule 1, field", 0., 150.),
        ("Rule 1, condition", 158., 130.),
        ("Rule 1, value", 296., 260.),
        ("Remove rule 1", 564., 28.),
    ];
    for (start, left, width) in columns {
        let (id, cell) = find_with_id(&nodes, Role::Button, start).expect(start);
        let (x, _) = placed(&nodes, id).expect(start);
        assert_eq!(x as f32 - f(rule.left()), left, "{start}");
        let cell = cell.bounds().expect(start);
        assert_eq!(cell.width() as f32, width, "{start}");
    }
    assert!(vcx.debug_bounds("smart-covers").is_some());
}

#[test]
fn the_count_waits_for_a_pause_and_asks_once() {
    let mut cx = TestAppContext::single();
    let fake = library();
    let asked = fake.smart_asked.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| {
        v.new_smart_shelf(cx);
        v.add_smart_rule(cx);
        v.set_smart_value(0, "to-read", cx);
        v.set_smart_condition(0, SmartCondition::IsNot, cx);
        v.set_smart_match(SmartMatch::Any, cx);
    });
    assert!(
        asked.lock().unwrap().is_empty(),
        "no question before the pause"
    );
    wait_for_the_count(vcx);
    let questions = asked.lock().unwrap().clone();
    assert_eq!(questions.len(), 1);
    assert_eq!(questions[0].matching, SmartMatch::Any);
    assert_eq!(questions[0].rules[0].condition, SmartCondition::IsNot);
    update(&view, vcx, |v, _, _| {
        assert_eq!(v.smart_form().unwrap().panel().title, "23 books match");
    });
}

#[test]
fn a_rule_that_is_not_complete_goes_out_of_the_question() {
    let mut cx = TestAppContext::single();
    let fake = library();
    let asked = fake.smart_asked.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| {
        v.edit_smart_shelf(&short_reads(), cx);
        v.add_smart_rule(cx);
    });
    wait_for_the_count(vcx);
    assert_eq!(asked.lock().unwrap().last().unwrap().rules.len(), 1);
    update(&view, vcx, |v, _, _| {
        let form = v.smart_form().unwrap();
        assert!(!form.can_save(&v.state.library.facets));
        assert_eq!(
            form.panel().line.as_deref(),
            Some("One rule is not complete. It does not count yet.")
        );
    });
}

#[test]
fn create_saves_closes_and_chooses_the_new_shelf() {
    let mut cx = TestAppContext::single();
    let fake = library();
    let saved = fake.smart_saved.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    let form = SmartForm::with("Soon", short_reads().rules);
    update(&view, vcx, |v, _, cx| {
        v.open_smart_form(form, cx);
        v.save_smart_shelf(cx);
    });
    let saved = saved.lock().unwrap().clone();
    assert_eq!(saved.len(), 1);
    assert_eq!(saved[0].0, None);
    assert_eq!(saved[0].1, "Soon");
    update(&view, vcx, |v, _, _| {
        assert!(v.smart_form().is_none());
        assert_eq!(v.state.library.query.filter.smart_shelves, ["a"]);
    });
}

#[test]
fn a_second_press_before_the_reply_makes_one_shelf() {
    let mut cx = TestAppContext::single();
    let fake = library();
    let saved = fake.smart_saved.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    let form = SmartForm::with("Soon", short_reads().rules);
    update(&view, vcx, |v, _, cx| {
        v.open_smart_form(form, cx);
        v.save_smart_shelf(cx);
        v.save_smart_shelf(cx);
    });
    assert_eq!(saved.lock().unwrap().len(), 1);
}

#[test]
fn a_create_that_fails_keeps_the_sheet_and_works_again() {
    let mut cx = TestAppContext::single();
    let fake = library();
    let (saved, fails) = (fake.smart_saved.clone(), fake.saves_fail.clone());
    *fails.lock().unwrap() = true;
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    let form = SmartForm::with("Soon", short_reads().rules);
    update(&view, vcx, |v, _, cx| {
        v.open_smart_form(form, cx);
        v.save_smart_shelf(cx);
    });
    update(&view, vcx, |v, _, cx| {
        assert_eq!(
            v.state.notices.message.as_deref(),
            Some("The shelf was not saved. The disk is full.")
        );
        assert_eq!(v.smart_form().unwrap().name, "Soon");
        *fails.lock().unwrap() = false;
        v.save_smart_shelf(cx);
    });
    assert_eq!(saved.lock().unwrap().len(), 1);
    update(&view, vcx, |v, _, _| assert!(v.smart_form().is_none()));
}

#[test]
fn edit_keeps_the_id_and_delete_asks_first() {
    let mut cx = TestAppContext::single();
    let fake = library();
    let (saved, removed) = (fake.smart_saved.clone(), fake.smart_removed.clone());
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| {
        v.toggle_facet(FacetKind::SmartShelf, "a", cx);
        v.edit_smart_shelf(&short_reads(), cx);
    });
    update(&view, vcx, |v, window, cx| {
        v.ask_delete_smart_shelf(true, window, cx)
    });
    assert!(vcx.debug_bounds("smart-delete-alert").is_some());
    assert!(removed.lock().unwrap().is_empty());
    update(&view, vcx, |v, _, cx| v.delete_smart_shelf(cx));
    assert_eq!(*removed.lock().unwrap(), ["a"]);
    update(&view, vcx, |v, _, _| {
        assert!(v.smart_form().is_none());
        assert!(v.state.library.query.filter.smart_shelves.is_empty());
    });
    update(&view, vcx, |v, _, cx| {
        v.edit_smart_shelf(&short_reads(), cx);
        v.save_smart_shelf(cx);
    });
    assert_eq!(saved.lock().unwrap()[0].0.as_deref(), Some("a"));
}

#[test]
fn a_rule_of_a_newer_app_shows_as_a_note_and_can_go() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, library(), Appearance::default(), 1280., 800.);
    let mut shelf = short_reads();
    shelf.rules.rules.push(SmartRule {
        field: SmartField::Other("mood".into()),
        condition: SmartCondition::Is,
        value: "calm".into(),
    });
    update(&view, vcx, |v, _, cx| v.edit_smart_shelf(&shelf, cx));
    assert!(vcx.debug_bounds("smart-rule 1").is_some());
    update(&view, vcx, |v, _, cx| {
        assert!(v.smart_form().unwrap().can_save(&v.state.library.facets));
        v.remove_smart_rule(1, cx);
    });
    update(&view, vcx, |v, _, _| {
        assert_eq!(v.smart_form().unwrap().rules.rules.len(), 1);
    });
}

#[test]
fn a_field_of_the_field_menu_starts_its_rule_again() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, library());
    update(&view, vcx, |v, _, cx| {
        v.edit_smart_shelf(&short_reads(), cx);
        v.toggle_menu(Menu::SmartField(0), cx);
    });
    assert!(vcx.debug_bounds("smart-menu").is_some());
    let nodes = tree(vcx);
    let status = node_of(&nodes, Role::MenuItemRadio, "Status");
    assert_eq!(status.toggled(), Some(Toggled::True));
    let (pages, _) = find_with_id(&nodes, Role::MenuItemRadio, "Pages").expect("the field Pages");
    a11y_press(vcx, pages);
    view.read_with(vcx, |v, _| {
        assert_eq!(v.desk.menu, None);
        let rule = &v.smart_form().unwrap().rules.rules[0];
        assert_eq!(rule.field, SmartField::Pages);
        assert_eq!(rule.condition, SmartCondition::IsUnder);
        assert_eq!(rule.value, "");
    });
}

#[test]
fn the_sheet_of_a_new_smart_shelf_keeps_the_focus() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_victorian_library(&mut cx);
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Filter, cx));
    assert!(
        tab_to(vcx, "New smart shelf", 30),
        "Tab reaches New smart shelf"
    );
    press(vcx, "enter");
    settle(vcx);
    let nodes = tree(vcx);
    let (sheet, _) = with_role(&nodes, Role::Dialog)
        .into_iter()
        .find(|(n, _)| n.label() == Some("New smart shelf"))
        .expect("the sheet is a dialog");
    assert!(sheet.is_modal());
    let field = focused(vcx);
    assert!(
        field.as_ref().is_some_and(|(r, _)| *r == Role::TextInput),
        "the name has the focus: {field:?}"
    );
    for _ in 0..8 {
        press(vcx, "tab");
        let stop = focused(vcx);
        assert!(
            stop.as_ref()
                .is_some_and(|(_, n)| !n.starts_with("Sort") && !n.starts_with("Filter")),
            "Tab left the sheet: {stop:?}"
        );
    }
}

#[test]
fn the_controls_of_a_smart_shelf_say_their_rule_and_a_new_rule_takes_the_focus() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_victorian_library(&mut cx);
    update(&view, vcx, |v, _, cx| v.new_smart_shelf(cx));
    let nodes = tree(vcx);
    assert!(
        with_role(&nodes, Role::Button)
            .iter()
            .any(|(_, n)| n == "Books that match all of these rules"),
        "the choice of all or any says its sentence"
    );
    let (dialog, _) = with_role(&nodes, Role::Dialog)
        .into_iter()
        .find(|(n, _)| n.label() == Some("New smart shelf"))
        .expect("the sheet");
    assert!(dialog.description().is_some(), "the line of the sheet");
    update(&view, vcx, |v, _, cx| v.add_smart_rule(cx));
    settle(vcx);
    let field = focused(vcx);
    assert!(
        field
            .as_ref()
            .is_some_and(|(_, n)| n == "Rule 1, field: Status"),
        "the new rule has the focus: {field:?}"
    );
    let nodes = tree(vcx);
    let buttons: Vec<String> = with_role(&nodes, Role::Button)
        .into_iter()
        .map(|(_, n)| n)
        .collect();
    assert!(
        buttons.iter().any(|n| n == "Rule 1, condition: is"),
        "{buttons:?}"
    );
    assert!(
        buttons.iter().any(|n| n.starts_with("Rule 1, value:")),
        "{buttons:?}"
    );
    assert!(buttons.iter().any(|n| n == "Remove rule 1"), "{buttons:?}");
    assert!(
        !buttons.iter().any(|n| n == "of these rules"),
        "{buttons:?}"
    );
    vcx.executor().advance_clock(ryn_ui::window::SEARCH_PAUSE);
    settle(vcx);
    assert!(
        said(vcx).iter().any(|s| s == "No rule is complete yet"),
        "{:?}",
        said(vcx)
    );
}

#[test]
fn the_pencil_of_a_smart_shelf_says_what_it_edits() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, shelves_fake());
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Filter, cx));
    let nodes = tree(vcx);
    assert!(
        nodes
            .values()
            .any(|n| n.role() == Role::Button
                && n.label() == Some("Edit the smart shelf Short books")),
        "the pencil has a name"
    );
}

#[test]
fn the_count_of_a_smart_shelf_is_said_after_a_pause_only() {
    let mut cx = TestAppContext::single();
    let mut books = two_books_counted();
    books.smart_preview = SmartPreview {
        count: 5,
        books: vec![],
    };
    let (view, vcx) = open_with(&mut cx, books);
    update(&view, vcx, |v, _, cx| {
        v.new_smart_shelf(cx);
        v.add_smart_rule(cx);
        v.set_smart_field(0, SmartField::Pages, cx);
        v.set_smart_value(0, "2", cx);
    });
    let heard = said(vcx);
    assert!(
        !heard.iter().any(|w| w.starts_with("Counting")),
        "{heard:?}"
    );
    vcx.executor().advance_clock(ryn_view::smart::PREVIEW_DELAY);
    settle(vcx);
    update(&view, vcx, |v, _, cx| v.set_smart_value(0, "20", cx));
    vcx.executor().advance_clock(ryn_view::smart::PREVIEW_DELAY);
    settle(vcx);
    let heard = said(vcx);
    assert!(
        !heard
            .iter()
            .any(|w| w.starts_with("Counting") || w.ends_with("books match")),
        "the count waits for the pause: {heard:?}"
    );
    vcx.executor().advance_clock(ryn_ui::window::SEARCH_PAUSE);
    settle(vcx);
    let heard = said(vcx);
    assert!(heard.iter().any(|w| w == "5 books match"), "{heard:?}");
}

#[test]
fn the_count_of_a_smart_shelf_keeps_its_status_while_its_words_stay() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, two_books_counted());
    update(&view, vcx, |v, _, cx| {
        v.new_smart_shelf(cx);
        v.add_smart_rule(cx);
    });
    vcx.executor().advance_clock(ryn_ui::window::SEARCH_PAUSE);
    settle(vcx);
    let status = |vcx: &mut VisualTestContext| {
        tree(vcx)
            .into_iter()
            .find(|(_, n)| n.role() == Role::Status && n.label() == Some("No rule is complete yet"))
            .map(|(id, _)| id)
    };
    let before = status(vcx).expect("the count is said once the rules settle");
    update(&view, vcx, |v, _, cx| {
        v.set_smart_field(0, SmartField::Pages, cx)
    });
    assert_eq!(status(vcx), Some(before), "while the rules change");
    vcx.executor().advance_clock(ryn_ui::window::SEARCH_PAUSE);
    settle(vcx);
    assert_eq!(status(vcx), Some(before), "after the pause");
}

#[test]
fn the_check_box_of_a_smart_shelf_says_that_it_is_a_smart_shelf() {
    let mut cx = TestAppContext::single();
    let mut books = two_books_counted();
    books.facets.shelves = vec![value("Victorian", 1)];
    books.facets.smart_shelves = vec![SmartShelf {
        id: "a".into(),
        name: "Short books".into(),
        count: 1,
        ..SmartShelf::default()
    }];
    let (view, vcx) = open_with(&mut cx, books);
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Filter, cx));
    let nodes = tree(vcx);
    let smart = node_of(&nodes, Role::CheckBox, "Short books");
    assert_eq!(
        smart.description(),
        Some("smart shelf, 1 of 2, Up and Down move to the others")
    );
    let plain = node_of(&nodes, Role::CheckBox, "Victorian");
    assert_eq!(plain.description(), Some("2 of 2"));
}

#[test]
fn a_synced_rule_shows_no_hidden_character_and_a_save_keeps_its_value() {
    let mut cx = TestAppContext::single();
    let mut fake = library();
    let rule = |field, value: &str| SmartRule {
        field,
        condition: SmartCondition::Is,
        value: value.into(),
    };
    let rules = SmartRules {
        matching: SmartMatch::Other("mo\u{202e}st".into()),
        rules: vec![
            rule(SmartField::Shelf, "Vic\u{202e}torian"),
            rule(SmartField::Tag, "Fan\u{202e}tasy"),
        ],
    };
    fake.facets.smart_shelves[0].rules = rules.clone();
    let shelf = fake.facets.smart_shelves[0].clone();
    let saved = fake.smart_saved.clone();
    let (view, vcx) = open_with(&mut cx, fake);
    update(&view, vcx, |v, _, cx| v.edit_smart_shelf(&shelf, cx));
    let texts: Vec<String> = tree(vcx)
        .values()
        .flat_map(|node| [node.label(), node.value()])
        .flatten()
        .map(str::to_owned)
        .collect();
    for shown in ["most", "Victorian", "Fantasy"] {
        assert!(
            texts.iter().any(|text| text.contains(shown)),
            "{shown}: {texts:?}"
        );
    }
    assert!(!texts.iter().any(|t| t.contains('\u{202e}')), "{texts:?}");
    update(&view, vcx, |v, _, cx| v.save_smart_shelf(cx));
    assert_eq!(saved.lock().unwrap()[0].2, rules);
}
