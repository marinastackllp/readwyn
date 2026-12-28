use crate::common::*;
use gpui::accesskit::Role;
use gpui::{Bounds, Entity, Pixels, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_text::text;
use ryn_ui::LibraryWindow;
use ryn_ui::window::Menu;
use ryn_view::edit::Field;
use ryn_view::intro::Intro;
use ryn_view::smart::SmartForm;
use ryn_view::state::Screen;

fn in_tamil() {
    ryn_text::set_language(ryn_text::Decision {
        language: "ta".to_owned(),
        wanted: "ta".to_owned(),
    });
    assert_eq!(
        text!("stats-screen-stats"),
        "புள்ளிவிவரங்கள்",
        "the process is in Tamil"
    );
}

fn width_of(text: &str, size: f32) -> f32 {
    text.chars().count() as f32 * 0.6 * size
}

fn inside(part: Bounds<Pixels>, whole: Bounds<Pixels>) -> bool {
    f(part.left()) >= f(whole.left()) - 0.5
        && f(part.right()) <= f(whole.right()) + 0.5
        && f(part.top()) >= f(whole.top()) - 0.5
        && f(part.bottom()) <= f(whole.bottom()) + 0.5
}

fn apart(a: Bounds<Pixels>, b: Bounds<Pixels>) -> bool {
    f(a.bottom()) <= f(b.top()) + 0.5
        || f(b.bottom()) <= f(a.top()) + 0.5
        || f(a.right()) <= f(b.left()) + 0.5
        || f(b.right()) <= f(a.left()) + 0.5
}

fn fetched(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    in_tamil();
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
fn the_cover_menu_leaves_its_button_clear() {
    ryn_test_rules::own_process!();
    let mut cx = TestAppContext::single();
    let (view, vcx) = fetched(&mut cx);
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Cover, cx));
    let button = bounds(vcx, "change-cover");
    let menu = bounds(vcx, "cover-menu");
    assert!(apart(button, menu), "{menu:?} over {button:?}");
    assert!(f(menu.top()) >= 0. && f(menu.bottom()) <= 800., "{menu:?}");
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

fn smart_library() -> Fake {
    let mut fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    fake.facets.shelves = vec![FacetValue {
        value: "Victorian".into(),
        count: 18,
    }];
    fake
}

fn rule(field: SmartField, condition: SmartCondition, value: &str) -> SmartRule {
    SmartRule {
        field,
        condition,
        value: value.into(),
    }
}

#[test]
fn a_condition_of_a_rule_shows_its_whole_label() {
    ryn_test_rules::own_process!();
    in_tamil();
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, smart_library(), Appearance::default(), 1280., 800.);
    let form = SmartForm::with(
        "Loved long ago",
        SmartRules {
            matching: SmartMatch::All,
            rules: vec![
                rule(SmartField::LastRead, SmartCondition::NotInLastDays, "365"),
                rule(SmartField::Status, SmartCondition::Is, ""),
            ],
        },
    );
    update(&view, vcx, |v, _, cx| v.open_smart_form(form, cx));
    let condition = bounds(vcx, "smart-condition-0");
    let value = bounds(vcx, "smart-value-1");
    let sheet = bounds(vcx, "smart-sheet");
    let wide = |label: &str| width_of(label, 13.5) + 41.;
    let not_in = text!("smart-condition-not-in-last-days");
    assert!(
        f(condition.size.width) >= wide(not_in) - 0.5,
        "{condition:?} for {not_in}"
    );
    let placeholder = text!("smart-placeholder-status");
    assert!(
        f(value.size.width) >= wide(placeholder) - 0.5,
        "{value:?} for {placeholder}"
    );
    assert!(inside(value, sheet), "{value:?} in {sheet:?}");
}

#[test]
fn the_choice_of_all_or_any_rules_is_in_tamil() {
    ryn_test_rules::own_process!();
    in_tamil();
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
    in_tamil();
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
fn a_name_of_a_top_list_shows_whole() {
    ryn_test_rules::own_process!();
    in_tamil();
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
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1600., 800.);
    update(&view, vcx, |v, _, cx| v.go(Screen::Stats, cx));
    let shown = bounds(vcx, "stats-top-name 0-0");
    let tops = bounds(vcx, "stats-tops");
    assert!(
        f(shown.size.width) >= width_of(name, 13.5) - 0.5,
        "{shown:?} for {name}"
    );
    assert!(inside(shown, tops), "{shown:?} in {tops:?}");
}

#[test]
fn the_buttons_of_the_send_again_alert_keep_one_line() {
    ryn_test_rules::own_process!();
    in_tamil();
    let mut cx = TestAppContext::single();
    let mut books = middlemarch_on_shelves();
    books.devices = vec![DeviceInfo {
        name: "KOBOeReader".into(),
        mount_point: std::path::PathBuf::from("/Volumes/KOBOeReader"),
        model: Some("Kobo Clara 2E".into()),
        key: Some("kobo:1".into()),
        ..Default::default()
    }];
    books.contents = Some(DeviceContents {
        in_library: vec![BookId(1)],
        ..Default::default()
    });
    let (view, vcx) = open_page(&mut cx, books);
    update(&view, vcx, |v, window, cx| {
        v.ask_send_again(false, window, cx)
    });
    let alert = bounds(vcx, "send-again-alert");
    for label in [
        text!("book-send-again-sync-first"),
        text!("book-send-again-now"),
        text!("book-cancel"),
    ] {
        let node = find_node(vcx, Role::Button, label).expect("the button");
        let b = node.bounds().unwrap();
        assert!(b.y1 - b.y0 <= 32.5, "{label}: {b:?}");
        assert!(
            b.x0 >= f64::from(f(alert.left())) && b.x1 <= f64::from(f(alert.right())),
            "{label}: {b:?} in {alert:?}"
        );
    }
}

#[test]
fn the_line_of_the_picture_of_the_last_slide_stays_in_its_card() {
    ryn_test_rules::own_process!();
    in_tamil();
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, two_books_counted());
    update(&view, vcx, |v, _, cx| v.open_intro(Intro::again(), cx));
    for _ in 0..5 {
        press(vcx, "right");
    }
    let card = bounds(vcx, "intro-picture-way add");
    let line = bounds(vcx, "intro-picture-way-line add");
    assert!(inside(line, card), "{line:?} in {card:?}");
}
