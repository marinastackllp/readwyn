//! The notice of a new version on Linux (`docs/platforms/linux.md`, "Updates";
//! `LinuxLibrary.dc.html`): the card in the sidebar above the device card, "Download",
//! and "Later".

use crate::common;

use common::*;
use gpui::TestAppContext;
use ryn_api::*;

fn notice(kind: UpdateKind) -> UpdateNotice {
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
