use std::sync::Arc;

use crate::common::*;
use gpui::{TestAppContext, VisualTestContext, px, size};
use ryn_api::*;
use ryn_ui::settings::SettingsWindow;
use ryn_ui::window::Menu;
use ryn_view::settings::state::Tab;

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

#[test]
fn the_line_of_the_library_switcher_takes_a_second_line() {
    ryn_test_rules::own_process!();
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
    assert!(f(switcher.size.height) >= 64., "{switcher:?}");
}

#[test]
fn the_libraries_menu_grows_to_its_widest_translated_line() {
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
    assert!(f(menu.size.width) > 300., "{menu:?}");
    assert!(f(menu.right()) <= 1280., "{menu:?}");
}

#[test]
fn the_buttons_of_a_library_go_under_its_lines() {
    ryn_test_rules::own_process!();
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

#[test]
fn continue_of_a_stopped_audiobook_goes_under_its_line() {
    ryn_test_rules::own_process!();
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
    assert!(f(line.size.height) <= 2. * 17., "{line:?}");
}
