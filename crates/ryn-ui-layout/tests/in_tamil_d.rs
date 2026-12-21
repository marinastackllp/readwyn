//! The screens of the library, Stats, Sync, Settings, the smart shelves, and the series in
//! Tamil (`docs/ui/text.md`, "The check of the screens in each language"). A Tamil text is
//! longer than English: each screen changes its layout, not the text. The language of a
//! process is set once, before its first text, so these tests have a binary of their own.
//!
//! The text of these tests is 0.6 em a letter (`common::FAKE_TEXT_EXCESS`), and each
//! letter and vowel sign of Tamil counts: a Tamil text is wider here than with a real face.

mod common;

use common::*;
use gpui::{Bounds, Pixels, TestAppContext};
use ryn_api::*;
use ryn_view::settings::state::Tab;
use ryn_view::smart::SmartForm;
use ryn_view::state::{BookTab, Layout, Screen};

fn in_tamil() {
    ryn_text::set_language(ryn_text::Decision {
        language: "ta".to_owned(),
        wanted: "ta".to_owned(),
    });
    assert_eq!(
        ryn_text::text!("stats-screen-stats"),
        "புள்ளிவிவரங்கள்",
        "the process is in Tamil"
    );
}

fn inside(part: Bounds<Pixels>, whole: Bounds<Pixels>) -> bool {
    f(part.left()) >= f(whole.left()) - 0.5
        && f(part.right()) <= f(whole.right()) + 0.5
        && f(part.top()) >= f(whole.top()) - 0.5
        && f(part.bottom()) <= f(whole.bottom()) + 0.5
}

/// T7: the tab of the library keeps room for its name. Without room beside the range, the
/// scope stands in a row under the toolbar, inside the window.
#[test]
fn the_scope_of_stats_keeps_its_tabs_whole() {
    in_tamil();
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, stats_fake(), Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.go(Screen::Stats, cx));
    settle(vcx);
    let this = bounds(vcx, "stats-this");
    let all = bounds(vcx, "stats-all");
    let range = bounds(vcx, "stats-range");
    assert!(f(this.size.width) >= 90., "the name has room: {this:?}");
    assert!(f(all.right()) <= 1280., "{all:?}");
    assert!(
        f(all.top()) >= f(range.bottom()) || f(this.left()) >= f(range.right()),
        "the scope is not over the range: {this:?} {range:?}"
    );
}

/// T26: a name of a top list keeps at least 96 px; the time and the count go under it.
#[test]
fn a_name_of_a_top_list_keeps_its_room() {
    in_tamil();
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, stats_fake(), Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.go(Screen::Stats, cx));
    settle(vcx);
    let name = bounds(vcx, "stats-top-name 0-0");
    let tops = bounds(vcx, "stats-tops");
    assert!(f(name.size.width) >= 96., "{name:?}");
    assert!(inside(name, tops), "{name:?} in {tops:?}");
}

/// T20: the headers wrap between their words, and a long status wraps in its cell: the
/// title keeps the room of its whole title.
#[test]
fn the_title_column_of_the_list_keeps_its_room() {
    in_tamil();
    let mut cx = TestAppContext::single();
    let mut fake = Fake::new(vec![detail(row(
        1,
        "Tomorrow, and Tomorrow, and Tomorrow",
        &["Gabrielle Zevin"],
    ))]);
    fake.rows[0].status = Some(ReadingStatus::CurrentlyReading);
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.set_layout(Layout::List, cx));
    settle(vcx);
    let title = bounds(vcx, "th-title");
    // The cover, the gap, the widest title text of 260 px, and the padding.
    assert!(f(title.size.width) >= 30. + 12. + 260. + 20., "{title:?}");
}

/// T50: the column of the device is as wide as its send button.
#[test]
fn the_send_button_of_a_row_stays_in_the_column_of_the_device() {
    in_tamil();
    let mut cx = TestAppContext::single();
    let mut fake = Fake::new(vec![
        detail(row(1, "Middlemarch", &["George Eliot"])),
        detail(row(2, "Persuasion", &["Jane Austen"])),
    ]);
    fake.devices = vec![kobo()];
    fake.contents = Some(DeviceContents {
        in_library: vec![BookId(1)],
        not_in_library: vec![],
        registered: None,
        not_yet_added: 0,
    });
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| {
        v.load_device_contents(cx);
        v.set_layout(Layout::List, cx);
    });
    settle(vcx);
    let at = bounds(vcx, "list-title 2").center();
    vcx.simulate_mouse_move(at, None, gpui::Modifiers::none());
    settle(vcx);
    let column = bounds(vcx, "th-device");
    let send = bounds(vcx, "row-send 2");
    assert!(
        send.left() >= column.left() && send.right() <= column.right(),
        "{send:?} in {column:?}"
    );
}

/// T25: while the Filter panel is open, the chips and "Clear all" end before it.
#[test]
fn the_filter_chips_end_before_the_filter_panel() {
    in_tamil();
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(
        &mut cx,
        victorian_library(),
        Appearance::default(),
        1280.,
        800.,
    );
    update(&view, vcx, |v, _, cx| {
        v.toggle_facet(FacetKind::Shelf, "Victorian", cx);
        v.toggle_facet(FacetKind::Author, "George Eliot", cx);
        v.toggle_menu(ryn_ui::window::Menu::Filter, cx);
    });
    settle(vcx);
    let panel = bounds(vcx, "filter-menu");
    let clear = bounds(vcx, "chips-clear-all");
    assert!(f(clear.right()) < f(panel.left()), "{clear:?} {panel:?}");
}

/// T38: "Not in this library" wraps inside the dashed box of a series.
#[test]
fn not_in_this_library_stays_in_its_box() {
    in_tamil();
    let mut cx = TestAppContext::single();
    let mut fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    let book = |id, title: &str, number: f64| SeriesPlace::Book {
        number,
        row: row(id, title, &["Anthony Trollope"]),
        finished: false,
    };
    fake.series_page = SeriesPage {
        name: "Chronicles of Barsetshire".into(),
        authors: vec!["Anthony Trollope".into()],
        books: 2,
        size: Some(3),
        read: Some(0),
        next: None,
        places: vec![
            book(2, "The Warden", 1.),
            SeriesPlace::Missing { from: 2, to: 2 },
            book(3, "Doctor Thorne", 3.),
        ],
    };
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| {
        v.open_series("Chronicles of Barsetshire", cx)
    });
    settle(vcx);
    let gap = bounds(vcx, "series-gap 2");
    let text = bounds(vcx, "series-gap-text 2");
    assert!(inside(text, gap), "{text:?} in {gap:?}");
}

fn smart_library() -> Fake {
    let mut fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    fake.facets.shelves = vec![value("Victorian", 18)];
    fake
}

fn rule(field: SmartField, condition: SmartCondition, value: &str) -> SmartRule {
    SmartRule {
        field,
        condition,
        value: value.into(),
    }
}

fn rules(rules: Vec<SmartRule>) -> SmartRules {
    SmartRules {
        matching: SmartMatch::All,
        rules,
    }
}

/// T17: the field and the condition of a rule are as wide as their labels.
#[test]
fn the_selects_of_a_rule_show_their_whole_labels() {
    in_tamil();
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, smart_library(), Appearance::default(), 1280., 800.);
    let form = SmartForm::with(
        "Loved long ago",
        rules(vec![rule(SmartField::Rating, SmartCondition::IsUnder, "8")]),
    );
    update(&view, vcx, |v, _, cx| v.open_smart_form(form, cx));
    settle(vcx);
    let field = bounds(vcx, "smart-field-0");
    let condition = bounds(vcx, "smart-condition-0");
    let rule = bounds(vcx, "smart-rule 0");
    // The label, at 0.6 em a letter of 13.5 px, and the padding, the edges, the gap, and
    // the caret of the select.
    let wide = |label: &str| label.chars().count() as f32 * 0.6 * 13.5 + 41.;
    let field_label = ryn_text::text!("smart-field-rating");
    let condition_label = ryn_text::text!("smart-condition-is-under");
    assert!(
        f(field.size.width) >= wide(field_label).min(150.),
        "{field:?}"
    );
    assert!(
        f(condition.size.width) >= wide(condition_label).min(200.),
        "{condition:?}"
    );
    assert!(f(condition.right()) <= f(rule.right()), "{condition:?}");
}

/// T49: the sentence of a rule of a newer version wraps inside its box.
#[test]
fn a_rule_of_a_newer_version_stays_in_its_box() {
    in_tamil();
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, smart_library(), Appearance::default(), 1280., 800.);
    let form = SmartForm::with(
        "Calm",
        rules(vec![rule(
            SmartField::Other("mood".into()),
            SmartCondition::Is,
            "calm",
        )]),
    );
    update(&view, vcx, |v, _, cx| v.open_smart_form(form, cx));
    settle(vcx);
    let rule = bounds(vcx, "smart-rule 0");
    let text = bounds(vcx, "smart-rule-unknown 0");
    assert!(inside(text, rule), "{text:?} in {rule:?}");
}

/// T22: the chip "Experimental" of the review shows beside or under the title, not under
/// the tabs of the direction.
#[test]
fn the_chip_experimental_of_the_review_shows() {
    in_tamil();
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_library_with_review(&mut cx);
    update(&view, vcx, |v, window, cx| {
        v.preview_sync(
            std::path::PathBuf::from(MOUNT),
            SyncDirection::FromDevice,
            window,
            cx,
        )
    });
    settle(vcx);
    let title = bounds(vcx, "sync-review-title");
    let chip = bounds(vcx, "experimental-tag");
    assert!(inside(chip, title), "{chip:?} in {title:?}");
}

/// T51: the head of the books that only the device has wraps, and "Hide" stays in its card.
#[test]
fn hide_of_the_books_only_on_the_device_stays_in_its_card() {
    in_tamil();
    let mut cx = TestAppContext::single();
    let mut fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    fake.devices = vec![kobo()];
    fake.contents = Some(DeviceContents {
        in_library: vec![BookId(1)],
        not_in_library: vec![device_book(
            "The Kobo Store sampler",
            "Rakuten Kobo",
            "sampler.kepub.epub",
        )],
        registered: None,
        not_yet_added: 0,
    });
    let (view, vcx) = open_sync(&mut cx, fake);
    update(&view, vcx, |v, _, cx| {
        v.state.sync.show_device_extras = true;
        cx.notify();
    });
    settle(vcx);
    let card = bounds(vcx, "sync-device-only");
    let toggle = bounds(vcx, "device-extras");
    assert!(inside(toggle, card), "{toggle:?} in {card:?}");
}

/// T52: the field of the name of the device takes the room beside Save and Cancel.
#[test]
fn the_name_of_the_device_has_room_while_it_is_renamed() {
    in_tamil();
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_devices(&mut cx, Devices::new(vec![kobo_with_id()]));
    update(&view, vcx, |v, window, cx| {
        v.open_place(Screen::Sync, window, cx);
    });
    settle(vcx);
    update(&view, vcx, |v, window, cx| {
        v.start_device_rename(window, cx)
    });
    settle(vcx);
    let edit = bounds(vcx, "device-name-edit");
    let field = bounds(vcx, "device-name-field");
    assert!(f(field.size.width) >= 160., "{field:?} in {edit:?}");
}

/// T14: the list of the page-turn effects wraps beside its menu, inside the window.
#[test]
fn the_list_of_page_turns_wraps_inside_the_window() {
    in_tamil();
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, middlemarch(), Tab::Reading);
    let list = bounds(vcx, "settings-turn-animations");
    assert!(f(list.right()) <= 780., "{list:?}");
}

fn with_request() -> Fake {
    let mut backend = middlemarch();
    backend.server = Some(ServerStatus {
        enabled: true,
        running: true,
        name: "Sid’s iMac".into(),
        listen: ListenAddress::Network("192.168.1.20".into()),
        port: 7313,
        addresses: vec!["192.168.1.20:7313".into()],
        requests: 1,
        connected_macs: 2,
        ..ServerStatus::default()
    });
    backend.macs.lock().unwrap().requests = vec![PairRequest {
        id: "macbook-air".into(),
        name: "Sid’s MacBook Air".into(),
        address: "192.168.1.31".into(),
        number: "731054".into(),
        at: Timestamp(0),
    }];
    backend
}

/// T42: the status of Readwyn server wraps to a second line before it ends with "…".
#[test]
fn the_status_of_the_server_takes_two_lines() {
    in_tamil();
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, with_request(), Tab::Devices);
    let line = bounds(vcx, "server-state-line");
    assert!(f(line.size.height) > 17., "two lines: {line:?}");
    assert!(f(line.right()) <= 780., "{line:?}");
}

/// T62: "Port for devices" stays on the line of its field.
#[test]
fn the_port_stays_with_its_label() {
    in_tamil();
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_settings(&mut cx, with_request(), Tab::Devices);
    let pair = bounds(vcx, "port-pair");
    // One line: the field of 32 px and nothing under it.
    assert!(f(pair.size.height) <= 34., "{pair:?}");
}

/// T63: the row of a copy on the device keeps the name of the device whole: "Remove from
/// device" goes under the value when the row has no room for both.
#[test]
fn the_name_of_the_device_of_a_copy_stays_whole() {
    in_tamil();
    let mut cx = TestAppContext::single();
    let mut books = middlemarch();
    books.devices = vec![DeviceInfo {
        name: "KOBOeReader".into(),
        mount_point: std::path::PathBuf::from(MOUNT),
        model: Some("Kobo Clara 2E".into()),
        key: Some("kobo:1".into()),
        ..Default::default()
    }];
    books.device_files = vec![DeviceFile {
        key: "kobo:1".into(),
        device_name: "Kobo Clara 2E".into(),
        mount: MOUNT.into(),
        path: "Readwyn/Middlemarch.kepub.epub".into(),
        format: DeviceFileFormat::Kepub,
        size: 1_900_000,
        sent: Some(Timestamp(1_791_000_000_000)),
    }];
    let (_view, vcx) = open_page_on(&mut cx, books, BookTab::Details);
    let row = bounds(vcx, "book-device-row 0");
    let value = bounds(vcx, "book-device-value 0");
    assert!(inside(value, row), "{value:?} in {row:?}");
    // The format, the 13 letters of the name, and the note, at 0.6 em a letter.
    let note = ryn_text::text!("book-file-sent", date = "x");
    let whole = 13. * 0.6 * 13.5 + (note.chars().count() as f32) * 0.6 * 12.5;
    assert!(f(value.size.width) >= whole, "{value:?}");
}
