//! A list of Settings that loads again can put its rows in another order. The open menu and
//! the focused button of a row stay with the device or the library of the row.

use crate::common;

use std::sync::{Arc, Mutex};

use common::*;
use gpui::accesskit::Role;
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::settings::SettingsWindow;
use ryn_view::settings::state::Tab;

fn mac(id: &str, name: &str, connected: bool) -> PairedMac {
    PairedMac {
        id: id.into(),
        name: name.into(),
        level: Level::Reading,
        connected,
        last_connected: None,
        paired_at: Timestamp(0),
    }
}

fn request(id: &str, name: &str, at: i64) -> PairRequest {
    PairRequest {
        id: id.into(),
        name: name.into(),
        address: "192.168.1.31".into(),
        number: "731054".into(),
        at: Timestamp(at),
    }
}

fn server_with(macs: Vec<PairedMac>, requests: Vec<PairRequest>) -> Fake {
    let mut backend = middlemarch();
    backend.server = Some(ServerStatus {
        enabled: true,
        running: true,
        name: "Sid’s iMac".into(),
        port: 7313,
        ..ServerStatus::default()
    });
    *backend.macs.lock().unwrap() = ConnectedMacs {
        macs,
        requests,
        ..ConnectedMacs::default()
    };
    backend
}

fn load_again(
    view: &Entity<SettingsWindow>,
    vcx: &mut VisualTestContext,
    macs: &Arc<Mutex<ConnectedMacs>>,
    change: impl FnOnce(&mut ConnectedMacs),
) {
    change(&mut macs.lock().unwrap());
    view.update_in(vcx, |v, _, cx| v.reload(cx));
    settle(vcx);
}

fn open_menu(vcx: &mut VisualTestContext, button: &str) {
    assert!(tab_to_role_named(vcx, Role::Button, button), "{button}");
    press(vcx, "enter");
    assert!(menu_shows(vcx), "the menu of {button}");
}

fn menu_shows(vcx: &mut VisualTestContext) -> bool {
    tree(vcx).values().any(|n| n.role() == Role::Menu)
}

fn choose_admin(vcx: &mut VisualTestContext) {
    let admin = Level::Admin.label();
    assert!(
        move_to(vcx, "down", 8, |role, name| role == Role::MenuItemRadio
            && name == admin),
        "{:?}",
        focused(vcx)
    );
    press(vcx, "enter");
}

#[test]
fn the_open_access_menu_stays_with_its_device_when_the_rows_change_places() {
    let mut cx = TestAppContext::single();
    let backend = server_with(
        vec![
            mac("macbook", "Sid’s MacBook", true),
            mac("ipad", "Kids iPad", false),
        ],
        vec![],
    );
    let (macs, levels) = (backend.macs.clone(), backend.levels_set.clone());
    let (view, vcx) = open_settings(&mut cx, backend, Tab::Devices);
    open_menu(vcx, "Access of Sid’s MacBook: Read");
    load_again(&view, vcx, &macs, |m| {
        m.macs = vec![
            mac("ipad", "Kids iPad", true),
            mac("macbook", "Sid’s MacBook", false),
        ];
    });
    choose_admin(vcx);
    assert_eq!(
        *levels.lock().unwrap(),
        [("macbook".to_owned(), Level::Admin)]
    );
}

#[test]
fn the_open_access_menu_closes_when_its_device_goes() {
    let mut cx = TestAppContext::single();
    let backend = server_with(
        vec![
            mac("macbook", "Sid’s MacBook", true),
            mac("ipad", "Kids iPad", false),
        ],
        vec![],
    );
    let macs = backend.macs.clone();
    let (view, vcx) = open_settings(&mut cx, backend, Tab::Devices);
    open_menu(vcx, "Access of Sid’s MacBook: Read");
    load_again(&view, vcx, &macs, |m| {
        m.macs.remove(0);
    });
    assert!(!menu_shows(vcx));
    assert!(view.read_with(vcx, |v, _| v.menu.is_none()));
}

#[test]
fn the_open_access_menu_stays_with_its_request_when_another_device_asks() {
    let mut cx = TestAppContext::single();
    let backend = server_with(vec![], vec![request("macbook", "Sid’s MacBook", 1)]);
    let macs = backend.macs.clone();
    let (view, vcx) = open_settings(&mut cx, backend, Tab::Devices);
    open_menu(vcx, "Access of Sid’s MacBook: Read");
    load_again(&view, vcx, &macs, |m| {
        m.requests.insert(0, request("other", "Other device", 2));
    });
    choose_admin(vcx);
    let level = |id| view.read_with(vcx, |v, _| v.state.request_level(id));
    assert_eq!(
        (level("macbook"), level("other")),
        (Level::Admin, Level::Reading)
    );
}

#[test]
fn the_open_access_menu_closes_when_its_device_asks_again() {
    let mut cx = TestAppContext::single();
    let backend = server_with(vec![], vec![request("macbook", "Sid’s MacBook", 1)]);
    let macs = backend.macs.clone();
    let (view, vcx) = open_settings(&mut cx, backend, Tab::Devices);
    open_menu(vcx, "Access of Sid’s MacBook: Read");
    load_again(&view, vcx, &macs, |m| {
        m.requests = vec![request("macbook", "Sid’s MacBook", 2)];
    });
    assert!(!menu_shows(vcx));
}

#[test]
fn the_focused_allow_button_stays_with_its_request_when_another_device_asks() {
    let mut cx = TestAppContext::single();
    let backend = server_with(vec![], vec![request("macbook", "Sid’s MacBook", 1)]);
    let (macs, answered) = (backend.macs.clone(), backend.requests_answered.clone());
    let (view, vcx) = open_settings(&mut cx, backend, Tab::Devices);
    assert!(tab_to_role_named(vcx, Role::Button, "Allow Sid’s MacBook"));
    load_again(&view, vcx, &macs, |m| {
        m.requests.insert(0, request("other", "Other device", 2));
    });
    press(vcx, "enter");
    assert_eq!(
        *answered.lock().unwrap(),
        [("macbook".to_owned(), true, Level::Reading)]
    );
}

#[test]
fn the_open_space_menu_stays_with_its_library_when_the_rows_change_places() {
    let mut cx = TestAppContext::single();
    let mut backend = middlemarch();
    backend.libraries = vec![library("home", "Home library"), library("kids", "Kids")];
    let stored = backend.settings_3d.clone();
    let (view, vcx) = open_settings(&mut cx, backend, Tab::Library3d);
    click_on(vcx, "library3d-tier-0");
    assert!(menu_shows(vcx));
    view.update(vcx, |v, cx| {
        v.state.begin_move_library(1, 0);
        cx.notify();
    });
    settle(vcx);
    press(vcx, "down");
    press(vcx, "enter");
    let stored = stored.lock().unwrap().clone();
    let default = Library3dSettings::default();
    assert_ne!(
        stored.library(&LibraryId("home".into())),
        default.library(&LibraryId("home".into()))
    );
    assert_eq!(
        stored.library(&LibraryId("kids".into())),
        default.library(&LibraryId("kids".into()))
    );
}
