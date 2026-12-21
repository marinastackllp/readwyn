//! The replies of the Sync screen that come after a later request change nothing: the load
//! of the screen, the options of a device, and the contents of the device.

use super::*;

fn library(name: &str) -> LibraryId {
    LibraryId(name.to_owned())
}

fn kobo(key: &str) -> DeviceInfo {
    DeviceInfo {
        name: "KOBOeReader".into(),
        mount_point: "/Volumes/KOBOeReader".into(),
        key: Some(key.into()),
        ..Default::default()
    }
}

fn loaded(options: DeviceOptions) -> SyncLoaded {
    SyncLoaded {
        counts: None,
        options: Some(options),
        recent: Vec::new(),
        known: Vec::new(),
    }
}

#[test]
fn the_load_of_the_sync_screen_before_a_later_load_changes_nothing() {
    let mut sync = SyncState {
        devices: vec![kobo("kobo:1")],
        ..Default::default()
    };
    let own = DeviceOptions {
        skip_finished_when_reopened: true,
        convert_to_kepub: false,
        merge: true,
        kindle_content_type: ryn_api::KindleContentType::Ebok,
    };
    // The load before a click on an option reads the options before the click.
    let before = sync.load_request(Some(library("main")));
    let after = sync.load_request(Some(library("main")));
    sync.apply_load(
        &after,
        loaded(DeviceOptions {
            merge: false,
            ..own
        }),
    );
    sync.apply_load(&before, loaded(own));
    assert_eq!(
        sync.device_options,
        DeviceOptions {
            merge: false,
            ..own
        }
    );
}

#[test]
fn the_options_of_another_device_do_not_show() {
    let mut sync = SyncState {
        devices: vec![kobo("kobo:1")],
        ..Default::default()
    };
    let first = DeviceOptions {
        merge: false,
        ..DeviceOptions::default()
    };
    assert!(sync.apply_options_of(Some("kobo:1"), first));
    assert_eq!(sync.shown_options(), Some(first));
    let own = DeviceOptions {
        skip_finished_when_reopened: true,
        convert_to_kepub: false,
        merge: true,
        kindle_content_type: ryn_api::KindleContentType::Ebok,
    };
    // The load of the Kobo before, and a click on an option of the Kobo before: the Sync
    // screen shows another Kobo now, whose options have not loaded.
    let load = sync.load_request(Some(library("main")));
    let Some(click) = sync.device_options_request(DeviceOption::Merge) else {
        panic!("the options of kobo:1 show");
    };
    sync.devices = vec![kobo("kobo:2")];
    assert_eq!(sync.shown_options(), None);
    assert_eq!(sync.device_options_request(DeviceOption::Merge), None);
    sync.apply_load(&load, loaded(own));
    assert_eq!(sync.shown_options(), None);
    let _ = sync.apply_device_options(&click, own);
    assert_eq!(sync.shown_options(), None);

    // The defaults of Settings › E-readers do not show for a device with its own options.
    assert!(!sync.apply_options_of(None, own));
    assert_eq!(sync.shown_options(), None);
    assert!(sync.apply_options_of(Some("kobo:2"), own));
    assert_eq!(sync.shown_options(), Some(own));
}

#[test]
fn the_contents_of_the_device_of_the_library_before_a_switch_do_not_show() {
    let mut sync = SyncState {
        devices: vec![kobo("kobo:1")],
        ..Default::default()
    };
    let Some(before) = sync.device_contents_request(Some(library("novels"))) else {
        panic!("the device can answer");
    };
    let Some(after) = sync.device_contents_request(Some(library("work"))) else {
        panic!("the device can answer");
    };
    let contents = |book: u64| DeviceContents {
        in_library: vec![BookId(book)],
        ..Default::default()
    };
    sync.apply_device_contents(&after, contents(3));
    sync.apply_device_contents(&before, contents(7));
    assert_eq!(
        sync.device_contents.map(|c| c.in_library),
        Some(vec![BookId(3)])
    );
}
