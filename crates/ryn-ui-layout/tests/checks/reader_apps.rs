use crate::common;

use std::sync::Arc;

use common::*;
use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext, px, size};
use ryn_api::{
    Appearance, DamagedFile, ListenAddress, Network, ReaderApp, ReaderApps, ServerStatus, Timestamp,
};
use ryn_ui::settings::SettingsWindow;
use ryn_view::settings::reader_apps::ReaderAppSheet;
use ryn_view::settings::state::{Confirm, Tab};

fn server() -> ServerStatus {
    ServerStatus {
        enabled: true,
        running: true,
        name: "Sid’s iMac".into(),
        listen: ListenAddress::Network("192.168.1.20".into()),
        port: 7313,
        addresses: vec!["192.168.1.20:7313".into()],
        networks: vec![Network {
            name: "Wi-Fi".into(),
            ip: "192.168.1.20".into(),
        }],
        menu_bar_icon: true,
        ..ServerStatus::default()
    }
}

fn apps(list: Vec<ReaderApp>) -> ReaderApps {
    ReaderApps {
        sharing: true,
        server_enabled: true,
        listen: ListenAddress::Network("192.168.1.20".into()),
        port: 7314,
        addresses: vec!["http://192.168.1.20:7314/opds".into()],
        listen_error: None,
        apps: list,
        names: Vec::new(),
        ..ReaderApps::default()
    }
}

fn kindle() -> ReaderApp {
    ReaderApp {
        id: "kindle".into(),
        name: "Kindle Scribe KOReader".into(),
        user: "kindle-scribe-koreader".into(),
        added_at: Timestamp(0),
        last_connected: None,
        currently_reading: false,
    }
}

fn settings(
    cx: &mut TestAppContext,
    apps: ReaderApps,
) -> (Entity<SettingsWindow>, &mut VisualTestContext, Fake) {
    let mut backend = Fake::new(vec![]);
    backend.server = Some(server());
    *backend.reader_apps.lock().unwrap() = Some(apps);
    let shared = Fake {
        reader_apps: backend.reader_apps.clone(),
        reader_app_fails: backend.reader_app_fails.clone(),
        ..Fake::new(vec![])
    };
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let backend = Arc::new(backend);
    let (view, vcx) = cx
        .add_window_view(move |window, cx| SettingsWindow::new(backend, Tab::Devices, window, cx));
    vcx.simulate_resize(size(px(780.), px(2000.)));
    settle(vcx);
    (view, vcx, shared)
}

#[test]
fn a_new_reader_app_shows_its_password_once() {
    let mut cx = TestAppContext::single();
    let (view, vcx, fake) = settings(&mut cx, apps(vec![]));
    assert!(view.read_with(vcx, |v, _| {
        v.opds.state.apps.as_ref().is_some_and(|a| a.listening())
    }));
    let add = bounds(vcx, "add-reader-app");
    vcx.simulate_click(add.center(), Modifiers::none());
    settle(vcx);
    assert!(matches!(
        view.read_with(vcx, |v, _| v.opds.state.sheet.clone()),
        Some(ReaderAppSheet::Add {
            currently_reading: false
        })
    ));
    vcx.simulate_input("Boox Note Air");
    settle(vcx);
    let reading = bounds(vcx, "add-reader-app-reading");
    vcx.simulate_click(reading.center(), Modifiers::none());
    settle(vcx);
    let go = bounds(vcx, "add-reader-app-go");
    vcx.simulate_click(go.center(), Modifiers::none());
    settle(vcx);
    let sheet = view.read_with(vcx, |v, _| v.opds.state.sheet.clone());
    let Some(ReaderAppSheet::Added(added)) = sheet else {
        panic!("the sheet shows the sign-in: {sheet:?}");
    };
    assert_eq!(added.app.name, "Boox Note Air");
    assert!(added.app.currently_reading);
    assert_eq!(
        added.address.as_deref(),
        Some("http://192.168.1.20:7314/opds")
    );
    bounds(vcx, "reader-app-sheet");
    let done = bounds(vcx, "reader-app-done");
    vcx.simulate_click(done.center(), Modifiers::none());
    settle(vcx);
    assert!(view.read_with(vcx, |v, _| v.opds.state.sheet.is_none()));
    assert_eq!(
        fake.reader_apps
            .lock()
            .unwrap()
            .as_ref()
            .unwrap()
            .apps
            .len(),
        1
    );
    let names = view.read_with(vcx, |v, _| {
        v.opds
            .state
            .apps
            .as_ref()
            .unwrap()
            .apps
            .iter()
            .map(|a| a.name.clone())
            .collect::<Vec<_>>()
    });
    assert_eq!(names, ["Boox Note Air"]);
}

#[test]
fn the_checkbox_of_a_row_changes_currently_reading() {
    let mut cx = TestAppContext::single();
    let (view, vcx, fake) = settings(&mut cx, apps(vec![kindle()]));
    let check = bounds(vcx, "reader-app-reading 0");
    vcx.simulate_click(check.center(), Modifiers::none());
    settle(vcx);
    assert!(fake.reader_apps.lock().unwrap().as_ref().unwrap().apps[0].currently_reading);
    assert!(view.read_with(vcx, |v, _| {
        v.opds.state.apps.as_ref().unwrap().apps[0].currently_reading
    }));
}

#[test]
fn remove_asks_first() {
    let mut cx = TestAppContext::single();
    let (view, vcx, fake) = settings(&mut cx, apps(vec![kindle()]));
    let remove = bounds(vcx, "remove-reader-app 0");
    vcx.simulate_click(remove.center(), Modifiers::none());
    settle(vcx);
    assert_eq!(
        view.read_with(vcx, |v, _| v.state.confirm.clone()),
        Some(Confirm::RemoveReaderApp {
            id: "kindle".into(),
            name: "Kindle Scribe KOReader".into()
        })
    );
    let go = bounds(vcx, "confirm-go");
    vcx.simulate_click(go.center(), Modifiers::none());
    settle(vcx);
    assert!(
        fake.reader_apps
            .lock()
            .unwrap()
            .as_ref()
            .unwrap()
            .apps
            .is_empty()
    );
}

#[test]
fn without_readwyn_server_the_part_offers_no_reader_app() {
    let mut cx = TestAppContext::single();
    let mut off = apps(vec![kindle()]);
    off.server_enabled = false;
    off.addresses.clear();
    let (view, vcx, _) = settings(&mut cx, off);
    assert!(view.read_with(vcx, |v, _| {
        v.opds.state.apps.as_ref().is_some_and(|a| !a.listening())
    }));
    bounds(vcx, "remove-reader-app 0");
    let add = vcx.debug_bounds("add-reader-app");
    assert!(add.is_none(), "{add:?}");
}

#[test]
fn other_names_save_with_return_and_show_as_the_server_keeps_them() {
    let mut cx = TestAppContext::single();
    let (view, vcx, fake) = settings(&mut cx, apps(vec![kindle()]));
    let field = bounds(vcx, "reader-app-names");
    vcx.simulate_click(field.center(), Modifiers::none());
    settle(vcx);
    vcx.simulate_input("Mac.Home, nas.lan");
    vcx.simulate_keystrokes("enter");
    settle(vcx);
    let kept = fake
        .reader_apps
        .lock()
        .unwrap()
        .as_ref()
        .unwrap()
        .names
        .clone();
    assert_eq!(kept, ["mac.home", "nas.lan"]);
    assert_eq!(
        view.read_with(vcx, |v, _| v.opds.state.names_shown.clone()),
        Some(vec!["mac.home".to_owned(), "nas.lan".to_owned()])
    );
}

#[test]
fn a_reader_app_that_is_not_added_shows_why_in_the_sheet() {
    let mut cx = TestAppContext::single();
    let (view, vcx, fake) = settings(&mut cx, apps(vec![]));
    vcx.update(|window, _| window.set_a11y_forced(true));
    let why = "The disk of the reader apps is full.";
    *fake.reader_app_fails.lock().unwrap() = Some(why.into());
    let add = bounds(vcx, "add-reader-app");
    vcx.simulate_click(add.center(), Modifiers::none());
    settle(vcx);
    vcx.simulate_input("Boox Note Air");
    vcx.simulate_keystrokes("enter");
    settle(vcx);
    let sheet = bounds(vcx, "reader-app-sheet");
    let error = vcx
        .debug_bounds("reader-app-error")
        .expect("the sheet shows the error");
    assert!(
        error.top() >= sheet.top() && error.bottom() <= sheet.bottom(),
        "{error:?} in {sheet:?}"
    );
    assert!(shows_words(vcx, why));

    *fake.reader_app_fails.lock().unwrap() = None;
    vcx.simulate_keystrokes("enter");
    settle(vcx);
    assert!(!shows_words(vcx, why), "the next try takes the error away");
    let sheet = view.read_with(vcx, |v, _| v.opds.state.sheet.clone());
    assert!(
        matches!(&sheet, Some(ReaderAppSheet::Added(added)) if added.app.name == "Boox Note Air"),
        "{sheet:?}"
    );
}

#[test]
fn a_new_reader_app_says_that_the_catalogue_is_off_only_if_it_is_off() {
    let mut cx = TestAppContext::single();
    let mut port_in_use = apps(vec![]);
    port_in_use.addresses.clear();
    port_in_use.listen_error = Some("The catalogue cannot use the port 7314.".into());
    let (view, vcx, _) = settings(&mut cx, port_in_use);
    vcx.update(|window, _| window.set_a11y_forced(true));
    let add = bounds(vcx, "add-reader-app");
    vcx.simulate_click(add.center(), Modifiers::none());
    settle(vcx);
    vcx.simulate_input("Boox");
    vcx.simulate_keystrokes("enter");
    settle(vcx);
    let sheet = view.read_with(vcx, |v, _| v.opds.state.sheet.clone());
    assert!(
        matches!(&sheet, Some(ReaderAppSheet::Added(added)) if added.address.is_none()),
        "{sheet:?}"
    );
    assert!(shows_words(vcx, "boox"), "the sheet shows the user name");
    assert!(!shows_words(vcx, "The catalogue is off"));
}

#[test]
fn reader_apps_that_do_not_read_say_the_message_with_a_reset_also_while_the_share_is_off() {
    for sharing in [true, false] {
        let mut cx = TestAppContext::single();
        let unread = ReaderApps {
            sharing,
            addresses: Vec::new(),
            listen_error: Some(ryn_text::text!("core-file-unreadable", what = "apps")),
            unread: true,
            damaged: Some(DamagedFile::ReaderApps),
            ..apps(vec![])
        };
        let (view, vcx, _) = settings(&mut cx, unread);
        vcx.update(|window, _| {
            window.set_a11y_forced(true);
            window.refresh();
        });
        settle(vcx);
        let nodes = tree(vcx);
        let message = ryn_text::text!("core-file-unreadable", what = "apps");
        assert_eq!(times_said(&nodes, &message), 1);
        let none = ryn_text::text!("settings-reader-apps-no-reader-apps-yet-add");
        assert_eq!(times_said(&nodes, none), 0);
        let reset = bounds(vcx, "reset-reader-apps");
        vcx.simulate_click(reset.center(), Modifiers::none());
        settle(vcx);
        assert_eq!(
            view.read_with(vcx, |v, _| v.state.confirm.clone()),
            Some(Confirm::ResetFile {
                file: DamagedFile::ReaderApps
            })
        );
    }
}
