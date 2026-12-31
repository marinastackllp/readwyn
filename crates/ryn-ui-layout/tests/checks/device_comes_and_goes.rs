use crate::common;

use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::*;
use gpui::{TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_view::settings::state::Tab;
use ryn_view::state::{NotebookView, Screen};

use crate::common::notebook::two_saved_words;

type Connected = Arc<Mutex<Option<Vec<DeviceInfo>>>>;

fn connect(vcx: &mut VisualTestContext, connected: &Connected, devices: Vec<DeviceInfo>) {
    *connected.lock().unwrap() = Some(devices);
    vcx.executor().advance_clock(Duration::from_secs(2));
    settle(vcx);
}

#[test]
fn an_e_reader_that_connects_marks_its_books_and_its_end_ends_the_filter_of_its_books() {
    let mut cx = TestAppContext::single();
    let fake = kobo_fake();
    let connected = fake.next_devices.clone();
    *connected.lock().unwrap() = Some(vec![]);
    let (view, vcx) = open_with(&mut cx, fake);
    assert!(vcx.debug_bounds("device-badge 1").is_none());

    connect(vcx, &connected, vec![kobo()]);
    let screen = view.read_with(vcx, |v, _| v.state.screen);
    assert_eq!(screen, Screen::Sync, "the setting for a new e-reader");
    update(&view, vcx, |v, _, cx| v.go(Screen::Library, cx));
    assert!(vcx.debug_bounds("device-badge 1").is_some());
    assert!(vcx.debug_bounds("device-badge 2").is_none());

    update(&view, vcx, |v, _, cx| v.toggle_only_on_device(cx));
    assert!(vcx.debug_bounds("tile 1").is_some());
    assert!(vcx.debug_bounds("tile 2").is_none());

    connect(vcx, &connected, vec![]);
    assert!(vcx.debug_bounds("device-badge 1").is_none());
    assert!(vcx.debug_bounds("tile 2").is_some(), "the filter goes on");
}

#[test]
fn the_page_of_a_book_finds_its_file_on_an_e_reader_that_connects() {
    let mut cx = TestAppContext::single();
    let mut fake = kobo_fake();
    fake.device_files = vec![DeviceFile {
        key: "kobo:1".into(),
        device_name: "Kobo Clara 2E".into(),
        mount: MOUNT.into(),
        path: "Readwyn/Middlemarch.kepub.epub".into(),
        format: DeviceFileFormat::Kepub,
        size: 1_900_000,
        sent: None,
        other_program: false,
    }];
    let connected = fake.next_devices.clone();
    *connected.lock().unwrap() = Some(vec![]);
    let (view, vcx) = open_with(&mut cx, fake);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    let shown =
        |vcx: &mut VisualTestContext| view.read_with(vcx, |v, _| v.state.book.device_files.1.len());
    assert_eq!(shown(vcx), 0);
    connect(vcx, &connected, vec![kobo()]);
    assert_eq!(shown(vcx), 1);
}

#[test]
fn settings_follows_an_e_reader_that_connects_and_goes() {
    let mut cx = TestAppContext::single();
    let devices = Devices::new(vec![]);
    let connected = devices.connected.clone();
    let (_view, vcx) = open_devices(&mut cx, devices);
    let settings = vcx
        .update(|_, cx| ryn_ui::settings::open(Some(Tab::Ereaders), cx))
        .expect("the Settings window opens");
    settle(vcx);
    let mut follow = |devices: Vec<DeviceInfo>| {
        *connected.lock().unwrap() = devices;
        vcx.executor().advance_clock(Duration::from_secs(2));
        settle(vcx);
        settings
            .read_with(vcx, |v, _| {
                let shown = v.state.ereaders.iter();
                shown.map(|e| e.connected.is_some()).collect::<Vec<_>>()
            })
            .expect("the Settings window is open")
    };
    assert_eq!(follow(vec![]), [false]);
    assert_eq!(follow(vec![kobo_with_id()]), [true]);
    assert_eq!(follow(vec![]), [false]);
}

#[test]
fn apply_carries_only_the_ticked_changes_and_the_window_shows_what_changed() {
    let mut cx = TestAppContext::single();
    let mut fake = sync_fake_two_books();
    fake.sync_report = Some(SyncReport::default());
    fake.words = two_saved_words().words;
    let mut synced = fake.rows.clone();
    synced[0].percent_read = Some(62.);
    fake.synced_rows = Some(synced);
    let (applied, order) = (fake.syncs_applied.clone(), fake.call_order.clone());
    let (view, vcx) = open_with(&mut cx, fake);
    update(&view, vcx, |v, _, cx| {
        v.go(Screen::Notebook, cx);
        v.set_notebook_view(NotebookView::Words, cx);
    });
    update(&view, vcx, |v, window, cx| {
        v.preview_sync(MOUNT.into(), SyncDirection::FromDevice, window, cx)
    });
    update(&view, vcx, |v, _, cx| v.toggle_sync_row(2, cx));
    order.lock().unwrap().clear();
    press_button(vcx, "Apply");

    let choices = SyncChoices {
        merge: true,
        unchecked: vec![2],
    };
    assert_eq!(*applied.lock().unwrap(), [(1, choices)]);
    view.read_with(vcx, |v, _| {
        assert_eq!(v.state.library.rows[0].percent_read, Some(62.));
        assert_eq!(
            v.state.notices.message.as_deref(),
            Some("Applied 2 changes from Kobo Clara 2E.")
        );
    });
    let calls = order.lock().unwrap().clone();
    for load in ["device_books", "my_words"] {
        assert!(calls.contains(&load), "no {load} after the sync: {calls:?}");
    }
}
