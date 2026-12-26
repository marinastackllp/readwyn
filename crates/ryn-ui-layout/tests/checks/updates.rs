use crate::common;

use std::time::Duration;

use common::*;
use gpui::TestAppContext;
use ryn_api::*;

pub fn notice(kind: UpdateKind) -> UpdateNotice {
    UpdateNotice {
        kind,
        version: "0.2.0".into(),
        current: "0.1.0".into(),
        download: match kind {
            UpdateKind::App => "https://readwyn.com/download".into(),
            UpdateKind::Server => "https://readwyn.com/download/server".into(),
        },
        server_name: (kind == UpdateKind::Server).then(|| "Sid’s NAS".into()),
    }
}

#[test]
fn the_card_shows_the_app_first_and_later_hides_each_version() {
    let mut cx = TestAppContext::single();
    let fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    *fake.updates.lock().unwrap() = vec![notice(UpdateKind::App), notice(UpdateKind::Server)];
    let dismissed = fake.dismissed.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    let card = bounds(vcx, "update-card");
    let sidebar = bounds(vcx, "sidebar");
    assert!(card.left() >= sidebar.left() && card.right() <= sidebar.right());
    assert!(card.bottom() <= bounds(vcx, "nav-settings").top());
    let shown = |view: &gpui::Entity<ryn_ui::LibraryWindow>, vcx: &mut gpui::VisualTestContext| {
        view.update(vcx, |v, _| v.state.update_notice().map(|n| n.kind))
    };
    assert_eq!(shown(&view, vcx), Some(UpdateKind::App));
    let download = bounds(vcx, "update-download").center();
    vcx.simulate_click(download, gpui::Modifiers::none());
    settle(vcx);
    assert_eq!(
        vcx.opened_url().as_deref(),
        Some("https://readwyn.com/download")
    );
    let later = bounds(vcx, "update-later").center();
    vcx.simulate_click(later, gpui::Modifiers::none());
    settle(vcx);
    assert_eq!(
        *dismissed.lock().unwrap(),
        [(UpdateKind::App, "0.2.0".to_owned())]
    );
    assert_eq!(shown(&view, vcx), Some(UpdateKind::Server));
    update(&view, vcx, |v, _, cx| v.later_update(cx));
    assert_eq!(shown(&view, vcx), None);
    assert_eq!(dismissed.lock().unwrap().len(), 2);
}

#[test]
fn a_window_without_a_new_version_has_no_card() {
    let mut cx = TestAppContext::single();
    let fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    assert!(view.update(vcx, |v, _| v.state.update_notice().is_none()));
    assert!(vcx.debug_bounds("update-card").is_none());
}

fn nas() -> Connection {
    Connection {
        target: Target::AnotherMac {
            address: "192.168.1.20:7313".into(),
        },
        state: LinkState::Connected,
        level: Some(Level::Reading),
        ..Connection::this_mac("Sid’s NAS")
    }
}

#[test]
fn the_card_of_the_server_shows_at_the_start_when_the_first_ask_comes_before_the_connection() {
    let mut cx = TestAppContext::single();
    let mut fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    fake.connection = nas();
    *fake.updates_after_the_first_ask.lock().unwrap() = vec![notice(UpdateKind::Server)];
    let (_view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    assert!(vcx.debug_bounds("update-card").is_some());
}

#[test]
fn the_card_of_the_server_comes_and_goes_with_the_connection() {
    let mut cx = TestAppContext::single();
    let fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    let updates = fake.updates.clone();
    let connection = fake.next_connection.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    let mut change = |next: Connection, notices: Vec<UpdateNotice>| {
        *connection.lock().unwrap() = Some(next);
        *updates.lock().unwrap() = notices;
        vcx.executor().advance_clock(Duration::from_secs(4));
        settle(vcx);
        view.update(vcx, |v, _| v.state.update_notice().map(|n| n.kind))
    };
    let card = change(nas(), vec![notice(UpdateKind::Server)]);
    assert_eq!(card, Some(UpdateKind::Server));
    assert_eq!(change(Connection::this_mac("This Mac"), Vec::new()), None);
}
