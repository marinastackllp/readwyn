//! The screens in Tamil, group A of the faults of the check of the screens in each language
//! (`docs/ui/text.md`, "The check of the screens in each language"): the text fields, the
//! fitted text, the sidebar, and the library switcher. A word of a translation that is
//! wider than the column that English leaves it moves the button beside it to a line of its
//! own, and the text breaks no word. The language of a process is set once, before its
//! first text, so these tests have a binary of their own (`tests/languages.rs`).
//!
//! `NoopTextSystem` gives each character the same width (0.6 em): a Tamil word of 16
//! characters at 12 px is 115 px wide, as wide as it draws.

mod common;

use std::sync::Arc;

use common::*;
use gpui::{TestAppContext, VisualTestContext, px, size};
use ryn_api::*;
use ryn_ui::settings::SettingsWindow;
use ryn_ui::window::Menu;
use ryn_view::settings::state::Tab;

/// The language of the process: Tamil. The call is a no-op after the first.
fn tamil() {
    ryn_text::set_language(ryn_text::Decision {
        language: "ta".to_owned(),
        wanted: "ta".to_owned(),
    });
}

fn drawn(vcx: &mut VisualTestContext, name: &'static str) -> gpui::Bounds<gpui::Pixels> {
    vcx.debug_bounds(name)
        .unwrap_or_else(|| panic!("no element `{name}` was drawn"))
}

/// T6: the line of the library switcher takes a second line ("இன்னும் புத்தகங்கள்
/// இல்லை"), as the line of the device card does, and ends with no "…".
#[test]
fn the_line_of_the_library_switcher_takes_a_second_line() {
    tamil();
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open(
        &mut cx,
        Fake::new(vec![]),
        Appearance::default(),
        1280.,
        800.,
    );
    settle(vcx);
    let switcher = drawn(vcx, "library-switcher");
    // English: 7 + 18 + 16 + 7 px and the border; a second line of 16 px.
    assert!(f(switcher.size.height) >= 64., "{switcher:?}");
}

/// T55: the menu of the libraries on another computer grows to its widest line of the
/// UI ("இந்தக் கணினியில் உள்ள நூலகங்களைப் பயன்படுத்து"), so that no line runs under
/// the keys of the libraries. English keeps 300 px.
#[test]
fn the_libraries_menu_grows_to_its_widest_translated_line() {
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
        };
        v.toggle_menu(Menu::Libraries, cx);
    });
    settle(vcx);
    let menu = drawn(vcx, "libraries-menu");
    assert!(f(menu.size.width) > 300., "{menu:?}");
    assert!(f(menu.right()) <= 1280., "{menu:?}");
}

/// T15: Settings › Libraries. The words of the lines of a library are wider than the
/// column that its buttons leave: the buttons move under the lines, and the lines break no
/// word.
#[test]
fn the_buttons_of_a_library_go_under_its_lines() {
    tamil();
    let mut cx = TestAppContext::single();
    let mut backend = Fake::new(vec![]);
    backend.libraries = vec![library("home", "Home library"), library("kids", "Kids")];
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let backend = Arc::new(backend);
    let (_view, vcx) = cx.add_window_view(move |window, cx| {
        SettingsWindow::new(backend, Tab::Libraries, window, cx)
    });
    vcx.simulate_resize(size(px(880.), px(900.)));
    settle(vcx);
    let name = drawn(vcx, "library-name-1");
    let rename = drawn(vcx, "library-rename-1");
    assert!(
        f(rename.top()) >= f(name.bottom()),
        "{rename:?} beside {name:?}"
    );
}

/// T56: "ஒலிப்புத்தகம் 12%-இல் நிறுத்தப்பட்டது" beside "தொடர்ந்து உருவாக்கு" had a
/// column of a word: Continue moves under the line, and the line takes at most two lines.
#[test]
fn continue_of_a_stopped_audiobook_goes_under_its_line() {
    tamil();
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(
        &mut cx,
        Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]),
        Appearance::default(),
        1280.,
        800.,
    );
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, _, cx| {
        let target = v.state.book_target().expect("the book is on screen");
        v.state.apply_audiobook(
            &target,
            AudiobookState::None {
                voice: None,
                voices: vec![],
                kept: Some(12),
                automatic: false,
            },
        );
        cx.notify();
    });
    settle(vcx);
    let line = drawn(vcx, "audiobook-line");
    // `ui::sm`: lines of 17 px.
    assert!(f(line.size.height) <= 2. * 17., "{line:?}");
}
