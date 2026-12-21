//! The edit sheet, the smart shelves, Stats, an alert, and the introduction in Tamil: the
//! faults U14 to U19 of the second review (`docs/ui/text.md`, "The check of the screens in
//! each language"). A Tamil text is longer than English: each screen changes its layout,
//! not the text. The language of a process is set once, before its first text, so these
//! tests have a binary of their own. Each test sets Tamil at its start: the call is a no-op
//! after the first.
//!
//! The text of these tests is 0.6 em a letter, and each letter and vowel sign of Tamil
//! counts: a Tamil text is wider here than with a real face.

mod common;

use common::*;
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

/// The width of `text` at `size` px in the text system of these tests.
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

/// The edit sheet of Middlemarch after a fetch from Open Library added two genres, the
/// pages, and a description, and took the cover away, as the capture `edit-fetched` sets
/// it up.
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

/// U14: the menu of "Change cover" opens over its button when it has no room under it. It
/// never covers the button, also when the label of the button takes two lines.
#[test]
fn the_cover_menu_leaves_its_button_clear() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = fetched(&mut cx);
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Cover, cx));
    let button = bounds(vcx, "change-cover");
    let menu = bounds(vcx, "cover-menu");
    assert!(apart(button, menu), "{menu:?} over {button:?}");
    assert!(f(menu.top()) >= 0. && f(menu.bottom()) <= 800., "{menu:?}");
}

/// U15: the line of the fetched genres joins the names with the Tamil "and", and the
/// message places the names: no English word shows.
#[test]
fn the_line_of_the_added_genres_has_no_english_word() {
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

/// U16: the condition "not in the last" shows its whole label, and the value beside it
/// keeps the room of its placeholder: the sheet grows for the selects of the rules.
#[test]
fn a_condition_of_a_rule_shows_its_whole_label() {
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
    // The label, at 0.6 em a letter of 13.5 px, and the padding, the edges, the gap, and
    // the caret of the select.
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

/// U17: a name of a top list of Stats shows whole while its row has room for it: the time
/// and the count go under the name before the name ends with "…".
#[test]
fn a_name_of_a_top_list_shows_whole() {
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

/// U18: the default button of the alert "Send to device again" keeps its label on one
/// line: the alert grows for it.
#[test]
fn the_buttons_of_the_send_again_alert_keep_one_line() {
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

/// U19: the line of "Add books" in the picture of the last slide wraps inside its card.
#[test]
fn the_line_of_the_picture_of_the_last_slide_stays_in_its_card() {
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
