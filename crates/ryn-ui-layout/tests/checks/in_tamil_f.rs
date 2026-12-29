use crate::common::*;
use crate::in_tamil_d::{rule, smart_library};
use gpui::accesskit::Role;
use gpui::{Entity, TestAppContext, VisualTestContext, px, size};
use ryn_api::*;
use ryn_text::text;
use ryn_ui::LibraryWindow;
use ryn_ui::window::Menu;
use ryn_view::edit::Field;
use ryn_view::intro::Intro;
use ryn_view::smart::SmartForm;
use ryn_view::state::Screen;

fn fetched(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    in_language("ta");
    let (view, vcx) = open_with(cx, middlemarch_on_shelves());
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, window, cx| v.open_edit(window, cx));
    update(&view, vcx, |v, _, cx| {
        let lookup = MetadataLookup {
            sources_used: vec!["openlibrary".into()],
            page_count: Some(880),
            genres: vec!["Victorian".into(), "Romance".into()],
            ..MetadataLookup::default()
        };
        let description = "Middlemarch follows the lives of the people of a Midlands town.";
        v.edit_form_mut()
            .unwrap()
            .apply_lookup(&lookup, Some(description.into()));
        v.set_cover(None, Some("Open Library".into()), cx);
        v.edit_changed(cx);
    });
    (view, vcx)
}

#[test]
fn the_line_of_the_added_genres_has_no_english_word() {
    ryn_test_rules::own_process!();
    let mut cx = TestAppContext::single();
    let (view, vcx) = fetched(&mut cx);
    let words = update(&view, vcx, |v, _, _| {
        v.edit_form_mut().unwrap().added_words(&Field::Genres)
    })
    .expect("the genres gained two names");
    let line: String = words
        .iter()
        .map(|word| {
            word.iter()
                .map(|(text, _)| text.as_str())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join(" ");
    assert!(!line.split(' ').any(|word| word == "and"), "{line}");
    let and = ryn_text::text!("book-list-and", rest = "", last = "");
    assert!(line.contains(and.trim()), "{line}");
    let bold: Vec<&str> = words
        .iter()
        .flatten()
        .filter(|(_, bold)| *bold)
        .map(|(text, _)| text.as_str())
        .collect();
    assert_eq!(bold, ["Victorian", "Romance"]);
}

#[test]
fn the_choice_of_all_or_any_rules_is_in_tamil() {
    ryn_test_rules::own_process!();
    in_language("ta");
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, smart_library());
    let mut lines = Vec::new();
    for matching in [SmartMatch::All, SmartMatch::Any] {
        let form = SmartForm::with(
            "Loved long ago",
            SmartRules {
                matching,
                rules: vec![rule(SmartField::Status, SmartCondition::Is, "read")],
            },
        );
        update(&view, vcx, |v, _, cx| v.open_smart_form(form, cx));
        let before = text!("smart-matching-before");
        lines.extend(
            names_of_role(vcx, Role::Button)
                .into_iter()
                .filter(|name| name.starts_with(before)),
        );
    }
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::SmartMatch, cx));
    let choices = names_of_role(vcx, Role::MenuItemRadio);
    assert_eq!(choices.len(), 2, "{choices:?}");
    assert_eq!(lines.len(), 2, "{lines:?}");
    for (line, matching) in lines.iter().zip([SmartMatch::All, SmartMatch::Any]) {
        let choice = matching.label();
        assert!(line.contains(choice), "{choice} in {line}");
        assert!(choices.iter().any(|c| c == choice), "{choice}: {choices:?}");
    }
    for shown in lines.iter().chain(&choices) {
        assert!(
            !shown.chars().any(|c| c.is_ascii_alphabetic()),
            "an English word in {shown}"
        );
    }
}

#[test]
fn the_unit_of_a_rule_of_days_is_in_tamil() {
    ryn_test_rules::own_process!();
    in_language("ta");
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, smart_library());
    for (days, unit) in [("365", "நாட்கள்"), ("1", "நாள்"), ("", "நாட்கள்")]
    {
        let form = SmartForm::with(
            "Loved long ago",
            SmartRules {
                matching: SmartMatch::All,
                rules: vec![rule(
                    SmartField::LastRead,
                    SmartCondition::NotInLastDays,
                    days,
                )],
            },
        );
        update(&view, vcx, |v, _, cx| v.open_smart_form(form, cx));
        let texts = names_of_role(vcx, Role::Label);
        assert!(!texts.iter().any(|text| text == "days"), "{texts:?}");
        assert!(texts.iter().any(|text| text == unit), "{days:?}: {texts:?}");
    }
}

#[test]
fn a_name_of_a_top_list_keeps_its_room_and_shows_whole_in_a_wide_window() {
    ryn_test_rules::own_process!();
    in_language("ta");
    let mut cx = TestAppContext::single();
    let mut fake = stats_fake();
    let name = "Elizabeth Cleghorn Gaskell";
    if let Some(stats) = &mut fake.stats {
        stats.authors.by_time.insert(
            0,
            TopEntry {
                key: name.into(),
                name: name.into(),
                seconds: 70 * 3600,
                books: 3,
                libraries: Vec::new(),
            },
        );
    }
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.go(Screen::Stats, cx));
    let shown = bounds(vcx, "stats-top-name 0-0");
    let tops = bounds(vcx, "stats-tops");
    assert!(f(shown.size.width) >= 96., "{shown:?}");
    assert!(is_inside(shown, tops), "{shown:?} in {tops:?}");

    vcx.simulate_resize(size(px(1600.), px(800.)));
    settle(vcx);
    let shown = bounds(vcx, "stats-top-name 0-0");
    let tops = bounds(vcx, "stats-tops");
    assert!(
        f(shown.size.width) >= width_of(name, 13.5) - 0.5,
        "{shown:?} for {name}"
    );
    assert!(is_inside(shown, tops), "{shown:?} in {tops:?}");
}

#[test]
fn the_line_of_the_picture_of_the_last_slide_stays_in_its_card() {
    ryn_test_rules::own_process!();
    in_language("ta");
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, two_books_counted());
    update(&view, vcx, |v, _, cx| v.open_intro(Intro::again(), cx));
    for _ in 0..5 {
        press(vcx, "right");
    }
    let card = bounds(vcx, "intro-picture-way add");
    let line = bounds(vcx, "intro-picture-way-line add");
    assert!(is_inside(line, card), "{line:?} in {card:?}");
}
