use std::path::PathBuf;

use crate::common::*;
use gpui::accesskit::Role;
use gpui::{Bounds, Pixels, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_text::text;
use ryn_ui::window::{Menu, MenuSpot};
use ryn_view::state::{Layout, NotebookView, Screen};

fn tamil() {
    ryn_text::set_language(ryn_text::Decision {
        language: "ta".to_owned(),
        wanted: "ta".to_owned(),
    });
}

fn width_of(text: &str, size: f32) -> f32 {
    text.chars().count() as f32 * 0.6 * size
}

fn drawn(vcx: &mut VisualTestContext, name: &'static str) -> Bounds<Pixels> {
    vcx.debug_bounds(name)
        .unwrap_or_else(|| panic!("no element `{name}` was drawn"))
}

fn named(vcx: &mut VisualTestContext, name: String) -> Bounds<Pixels> {
    vcx.debug_bounds(Box::leak(name.into_boxed_str()))
        .expect("the element is drawn")
}

#[test]
fn the_menu_of_a_book_shows_its_last_item_in_the_window() {
    ryn_test_rules::own_process!();
    tamil();
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_library_with_kobo(&mut cx, kobo_counts_fake());
    settle(vcx);
    update(&view, vcx, |v, _, cx| {
        v.open_book_menu(BookId(1), MenuSpot::Pointer(400, 300), cx)
    });
    settle(vcx);
    let menu = drawn(vcx, "library-book-menu");
    assert!(f(menu.bottom()) <= 800., "{menu:?}");
    let line = width_of(text!("book-fetch-metadata-line"), 12.);
    assert!(line <= ryn_ui::ui::SECOND_LINE_MAX, "{line}");
    assert!(
        f(menu.size.width) >= 5. + 10. + 16. + 10. + line + 10. + 5. - 0.5,
        "{menu:?} is narrower than the line of {line} px"
    );
    let remove = text!("book-remove-menu");
    let nodes = tree(vcx);
    let item = nodes
        .values()
        .find(|n| n.role() == Role::MenuItem && name(&nodes, n).starts_with(remove))
        .and_then(|n| n.bounds())
        .unwrap_or_else(|| panic!("no item {remove:?}"));
    assert!(
        item.y1 <= f64::from(f(menu.bottom())) + 0.5,
        "{item:?} under the end of {menu:?}"
    );
}

#[test]
fn the_eject_button_stays_on_the_row_of_the_name_of_the_device() {
    ryn_test_rules::own_process!();
    tamil();
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_library_with_kobo(&mut cx, kobo_counts_fake());
    settle(vcx);
    let name = drawn(vcx, "device-name");
    let line = drawn(vcx, "device-line");
    let eject = drawn(vcx, "device-eject");
    let head = drawn(vcx, "device-card-head");
    assert!(
        f(eject.top()) < f(line.bottom()),
        "{eject:?} on a row of its own under {line:?}"
    );
    assert!(
        f(eject.right()) <= f(head.right()) + 4.,
        "{eject:?} in {head:?}"
    );
    if f(eject.top()) < f(line.top()) {
        assert!(
            f(eject.left()) >= f(name.right()),
            "{eject:?} after {name:?}"
        );
        assert!(
            f(line.right()) > f(eject.left()),
            "{line:?} under {eject:?}"
        );
    } else {
        assert!(
            f(line.right()) <= f(eject.left()),
            "{line:?} under {eject:?}"
        );
    }
}

#[test]
fn the_libraries_menu_holds_its_action_at_its_drawn_size() {
    ryn_test_rules::own_process!();
    tamil();
    let mut cx = TestAppContext::single();
    let mut fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    fake.libraries = vec![library("home", "Home library"), library("kids", "Kids")];
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| {
        v.state.server.connection = Connection {
            target: Target::AnotherMac {
                address: "192.168.1.20:7313".into(),
            },
            state: LinkState::Connected,
            name: "Sid’s iMac".into(),
            level: Some(Level::Reading),
            message: None,
            asked_for: None,
            headless: false,
            pairing_number: None,
            sent_nothing: false,
            refused_pin: None,
            guest_sees: Default::default(),
        };
        v.toggle_menu(Menu::Libraries, cx);
    });
    settle(vcx);
    let menu = drawn(vcx, "libraries-menu");
    let label = text!("window-use-libraries-here");
    let needed = 5. + 10. + 16. + 10. + width_of(label, 13.5) + 10. + 5.;
    assert!(
        f(menu.size.width) >= needed.min(460.) - 0.5,
        "{menu:?}: {needed} px for {label:?}"
    );
}

fn guest(cx: &mut TestAppContext) -> (gpui::Entity<ryn_ui::LibraryWindow>, &mut VisualTestContext) {
    tamil();
    let mut fake = middlemarch_on_shelves();
    fake.connection = Connection {
        target: Target::AnotherMac {
            address: "192.168.1.20:7461".into(),
        },
        state: LinkState::Connected,
        name: "Sid’s iMac".into(),
        level: Some(Level::Guest),
        message: None,
        asked_for: None,
        headless: false,
        pairing_number: None,
        sent_nothing: false,
        refused_pin: None,
        guest_sees: Default::default(),
    };
    let (view, vcx) = open(cx, fake, Appearance::default(), 1280., 1400.);
    settle(vcx);
    (view, vcx)
}

#[test]
fn the_heading_of_the_guest_card_breaks_no_word() {
    ryn_test_rules::own_process!();
    let mut cx = TestAppContext::single();
    let (_view, vcx) = guest(&mut cx);
    let heading = drawn(vcx, "guest-heading");
    let widest = text!("window-guest-private")
        .split_whitespace()
        .map(|word| width_of(word, 13.))
        .fold(0., f32::max);
    assert!(
        f(heading.size.width) >= widest - 0.5,
        "{heading:?} narrower than a word of {widest} px"
    );
    let card = drawn(vcx, "role-card");
    let badge = drawn(vcx, "guest-badge");
    assert!(f(badge.right()) <= f(card.right()), "{badge:?} in {card:?}");
}

fn sample_list(
    cx: &mut TestAppContext,
) -> (gpui::Entity<ryn_ui::LibraryWindow>, &mut VisualTestContext) {
    tamil();
    use ReadingStatus::*;
    let books = [
        ("Middlemarch", "George Eliot", CurrentlyReading),
        (
            "Tomorrow, and Tomorrow, and Tomorrow",
            "Gabrielle Zevin",
            CurrentlyReading,
        ),
        ("Piranesi", "Susanna Clarke", Read),
        ("Klara and the Sun", "Kazuo Ishiguro", Read),
        ("Persuasion", "Jane Austen", NextUp),
        ("Walden", "Henry David Thoreau", ToRead),
        ("Frankenstein", "Mary Shelley", DidNotFinish),
    ];
    let details = books
        .iter()
        .enumerate()
        .map(|(i, (title, author, status))| {
            let mut r = row(i as u64 + 1, title, &[author]);
            r.status = Some(*status);
            r.last_read = Some(Timestamp::parse_rfc3339("2025-07-19T10:00:00Z").unwrap());
            r.date_added = Timestamp::parse_rfc3339("2019-03-12T10:00:00Z").unwrap();
            detail(r)
        })
        .collect();
    let mut fake = Fake::new(details);
    fake.devices = vec![DeviceInfo {
        name: "KOBOeReader".into(),
        mount_point: PathBuf::from("/Volumes/KOBOeReader"),
        model: Some("Kobo Clara 2E".into()),
        key: Some("kobo:1".into()),
        ..Default::default()
    }];
    fake.contents = Some(DeviceContents {
        in_library: vec![BookId(1), BookId(3)],
        ..Default::default()
    });
    let (view, vcx) = open_library_with_kobo(cx, fake);
    update(&view, vcx, |v, _, cx| {
        v.set_layout(Layout::List, cx);
        for id in [3, 4, 5] {
            v.state.selection.toggle(BookId(id));
        }
        cx.notify();
    });
    settle(vcx);
    (view, vcx)
}

#[test]
fn the_titles_of_the_list_keep_their_room() {
    ryn_test_rules::own_process!();
    let mut cx = TestAppContext::single();
    let (_view, vcx) = sample_list(&mut cx);
    let whole = |title: &str| width_of(title, 13.).min(260.) - 0.5;
    let klara = named(vcx, "list-title 4".to_owned());
    assert!(
        f(klara.size.width) >= whole("Klara and the Sun"),
        "\"Klara and the Sun\" is cut: {klara:?}"
    );
    let long = "Tomorrow, and Tomorrow, and Tomorrow";
    let drawn = named(vcx, "list-title 2".to_owned());
    let device = named(vcx, "row-on-device 1".to_owned());
    assert!(
        f(drawn.size.width) >= whole(long) || f(drawn.right()) >= f(device.left()) - 20. - 1.,
        "{long:?} is cut before the end of its column: {drawn:?} {device:?}"
    );
}

fn three_words() -> Fake {
    let mut fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    let book = WordBook {
        library: LibraryId("home".into()),
        book: BookId(1),
    };
    let group = |headword: &str, sense: &str| WordGroup {
        headword: headword.into(),
        entry: Some(Entry {
            headword: headword.into(),
            parts: vec![PartOfSpeech {
                name: "adjective".into(),
                label: None,
                senses: vec![Sense {
                    number: Some(1),
                    text: sense.into(),
                    ..Sense::default()
                }],
            }],
            source: "Open English WordNet".into(),
            ..Entry::default()
        }),
        terms: vec![SavedWord {
            term: headword.into(),
            book: Some(book.clone()),
            book_title: Some("Middlemarch".into()),
            saved_at: Timestamp::parse_rfc3339("2026-10-09T10:00:00Z").unwrap(),
        }],
    };
    fake.words = MyWords {
        groups: vec![
            group("forlorn", "Sad and lonely."),
            group("perfunctory", "Done only because it has to be done."),
            group("liminal", "At or on both sides of a boundary."),
        ],
        books: vec![WordBookInfo {
            book,
            title: "Middlemarch".into(),
            thumb_path: None,
            words: 3,
        }],
        total: 3,
    };
    fake
}

#[test]
fn the_closed_words_keep_the_width_of_the_column_beside_an_open_entry() {
    ryn_test_rules::own_process!();
    tamil();
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, three_words(), Appearance::default(), 1280., 870.);
    update(&view, vcx, |v, _, cx| {
        v.go(Screen::Notebook, cx);
        v.set_notebook_view(NotebookView::Words, cx);
    });
    settle(vcx);
    update(&view, vcx, |v, _, cx| {
        v.toggle_word_group("perfunctory", cx)
    });
    settle(vcx);
    let column = drawn(vcx, "notebook-column");
    for index in 0..3 {
        let head = named(vcx, format!("word-head {index}"));
        assert!(
            f(head.right()) >= f(column.right()) - 1.,
            "word {index}: {head:?} in {column:?}"
        );
    }
    let date = named(vcx, "word-date forlorn".to_owned());
    assert!(
        f(date.right()) >= f(column.right()) - 80.,
        "{date:?} in {column:?}"
    );
}
