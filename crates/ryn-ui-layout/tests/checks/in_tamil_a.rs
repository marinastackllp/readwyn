use std::sync::Arc;

use crate::common::*;
use gpui::accesskit::Role;
use gpui::{TestAppContext, px, size};
use ryn_api::*;
use ryn_text::text;
use ryn_ui::settings::SettingsWindow;
use ryn_view::settings::state::Tab;

#[test]
fn the_line_of_the_library_switcher_takes_a_second_line() {
    ryn_test_rules::own_process!();
    in_language("ta");
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open(
        &mut cx,
        Fake::new(vec![]),
        Appearance::default(),
        1280.,
        800.,
    );
    settle(vcx);
    let switcher = bounds(vcx, "library-switcher");
    assert!(f(switcher.size.height) >= 64., "{switcher:?}");
}

#[test]
fn the_buttons_of_a_library_go_under_its_lines() {
    ryn_test_rules::own_process!();
    in_language("ta");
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
    let name = bounds(vcx, "library-name-1");
    let rename = bounds(vcx, "library-rename-1");
    assert!(
        f(rename.top()) >= f(name.bottom()),
        "{rename:?} beside {name:?}"
    );
}

#[test]
fn continue_of_a_stopped_audiobook_goes_under_its_line() {
    ryn_test_rules::own_process!();
    in_language("ta");
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(
        &mut cx,
        Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]),
        Appearance::default(),
        1280.,
        800.,
    );
    vcx.update(|window, _| window.set_a11y_forced(true));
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
    let line = bounds(vcx, "audiobook-line");
    assert!(f(line.size.height) <= 2. * 17., "{line:?}");
    let go_on = find_node(vcx, Role::Button, text!("listen-audiobook-continue"))
        .and_then(|n| n.bounds())
        .expect("the bounds of Continue");
    assert!(
        go_on.y0 >= f64::from(f(line.bottom())) - 0.5,
        "{go_on:?} under {line:?}"
    );
}
