use crate::common;

use std::sync::Arc;

use common::*;
use gpui::accesskit::Role;
use gpui::{TestAppContext, px, size};
use ryn_api::*;
use ryn_ui::settings::SettingsWindow;
use ryn_view::settings::state::Tab;

fn goodreads(connected: bool) -> ServiceInfo {
    ServiceInfo {
        id: "goodreads".into(),
        name: "Goodreads".into(),
        connected,
        last_synced: None,
        developer_key: ryn_api::DeveloperKeyState::Configured,
    }
}

#[test]
fn the_line_of_a_reading_service_stays_left_of_its_buttons() {
    let mut cx = TestAppContext::single();
    let mut backend = Fake::new(vec![]);
    backend.libraries = vec![library("home", "Home library")];
    backend.services = vec![goodreads(true)];
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let backend = Arc::new(backend);
    let (view, vcx) = cx
        .add_window_view(move |window, cx| SettingsWindow::new(backend, Tab::Services, window, cx));
    vcx.simulate_resize(size(px(880.), px(900.)));
    settle(vcx);
    let line = bounds(vcx, "service-line-0");
    let key = bounds(vcx, "service-key-0");
    let disconnect = bounds(vcx, "service-disconnect-0");
    assert!(line.right() <= key.left(), "{line:?} reaches {key:?}");
    assert!(
        key.right() <= disconnect.left(),
        "{key:?} reaches {disconnect:?}"
    );
    assert!(f(line.size.height) >= 34., "two lines: {line:?}");
    assert!(vcx.debug_bounds("library-name-0").is_none());

    let service = view.read_with(vcx, |view, _| view.state.services[0].clone());
    view.update_in(vcx, |view, window, cx| {
        view.open_service_key(&service, window, cx)
    });
    settle(vcx);
    let sheet = bounds(vcx, "service-key-sheet");
    let save = bounds(vcx, "service-key-save");
    assert!(
        f(sheet.left()) >= 0. && f(sheet.right()) <= 880.,
        "{sheet:?}"
    );
    assert!(f(sheet.bottom()) <= 900., "{sheet:?}");
    assert!(
        save.left() >= sheet.left() && save.right() <= sheet.right(),
        "{save:?} leaves {sheet:?}"
    );
    assert!(save.bottom() <= sheet.bottom(), "{save:?} leaves {sheet:?}");
}

#[test]
fn tab_reaches_the_developer_key_and_then_disconnect() {
    let mut cx = TestAppContext::single();
    let mut backend = middlemarch();
    backend.services = vec![goodreads(true)];
    let (_view, vcx) = open_settings(&mut cx, backend, Tab::Services);
    let mut order = Vec::new();
    for _ in 0..12 {
        press(vcx, "tab");
        if let Some((Role::Button, name)) = focused(vcx)
            && !order.contains(&name)
        {
            order.push(name);
        }
    }
    let at = |name: &str| order.iter().position(|n| n == name);
    let key = at("Developer key…");
    let disconnect = at("Disconnect Goodreads…");
    assert!(key.is_some() && disconnect.is_some(), "{order:?}");
    assert!(key < disconnect, "{order:?}");
}

#[test]
fn a_service_that_is_not_connected_offers_connect() {
    let mut cx = TestAppContext::single();
    let mut backend = middlemarch();
    backend.services = vec![goodreads(false)];
    let (_view, vcx) = open_settings(&mut cx, backend, Tab::Services);
    let names = buttons(vcx);
    let connect = names.iter().any(|b| b == "Connect Goodreads…");
    assert!(connect, "{names:?}");
    assert!(!names.iter().any(|b| b.starts_with("Rename")), "{names:?}");
}

#[test]
fn the_3d_library_starts_with_the_space_of_each_library() {
    let mut cx = TestAppContext::single();
    let mut backend = middlemarch();
    backend.libraries = vec![library("home", "Home library"), library("kids", "Kids")];
    let (_view, vcx) = open_settings(&mut cx, backend, Tab::Library3d);
    let tier = bounds(vcx, "library3d-tier-0");
    let speed = bounds(vcx, "look-speed");
    assert!(tier.bottom() <= speed.top(), "{tier:?} under {speed:?}");
    assert!(vcx.debug_bounds("library3d-tier-1").is_some());
    let names = buttons(vcx);
    assert!(
        names
            .iter()
            .any(|b| b.starts_with("3D space of Home library")),
        "{names:?}"
    );
}
