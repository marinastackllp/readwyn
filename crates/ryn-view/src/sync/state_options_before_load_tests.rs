//! A Kobo with its own options connects while the Sync screen holds the defaults of
//! Settings › E-readers. The load of the Sync screen reads the options of the Kobo only after
//! it counted the changes of both directions, which reads the whole Kobo database. Until
//! then, the switches of "Options for this device" do not show the defaults as the options
//! of the Kobo, and a click on one does not store them as its options (`docs/features.md`,
//! row 7: the Sync screen shows only the options of the device that it shows).

use std::collections::HashMap;

use parking_lot::Mutex;
use ryn_api::{ApiResult, DeviceInfo, DeviceOptions, LibraryId, PartialBackend};

use super::{DeviceOption, SyncState};
use crate::sync::actions;

const KEY: &str = "kobo:1";

/// A backend that keeps the defaults of Settings › E-readers and the own options of each
/// device, as the core does (`device_options`, `device_options_for`).
struct Options {
    defaults: Mutex<DeviceOptions>,
    own: Mutex<HashMap<String, DeviceOptions>>,
}

impl PartialBackend for Options {
    fn device_options(&self) -> ApiResult<DeviceOptions> {
        Ok(*self.defaults.lock())
    }

    fn set_device_options(&self, options: DeviceOptions) -> ApiResult<()> {
        *self.defaults.lock() = options;
        Ok(())
    }

    fn device_options_for(&self, key: &str) -> ApiResult<DeviceOptions> {
        Ok(self
            .own
            .lock()
            .get(key)
            .copied()
            .unwrap_or(*self.defaults.lock()))
    }

    fn set_device_options_for(&self, key: &str, options: DeviceOptions) -> ApiResult<()> {
        self.own.lock().insert(key.to_owned(), options);
        Ok(())
    }
}

#[test]
fn a_click_on_an_option_of_a_kobo_that_just_connected_keeps_its_own_options() {
    // The Kobo has its own options: no KEPUB, and "Keep finished books" on. The defaults of
    // Settings › E-readers are the defaults of the app: KEPUB on, "Keep finished books" off.
    let own = DeviceOptions {
        skip_finished_when_reopened: true,
        convert_to_kepub: false,
        merge: true,
        kindle_content_type: ryn_api::KindleContentType::Ebok,
    };
    let backend = Options {
        defaults: Mutex::new(DeviceOptions::default()),
        own: Mutex::new(HashMap::from([(KEY.to_owned(), own)])),
    };
    let library = LibraryId("main".to_owned());
    let mut sync = SyncState::default();

    // No device is connected: the Sync screen loads and has the defaults.
    let request = sync.load_request(Some(library.clone()));
    let Ok(loaded) = actions::load_sync(&backend, &request) else {
        panic!("load_sync failed");
    };
    sync.apply_load(&request, loaded);
    assert_eq!(
        sync.shown_options(),
        Some(DeviceOptions::default()),
        "precondition: without a device, the Sync screen has the defaults"
    );

    // The Kobo is plugged in. The watch of the devices finds it, and the window loads the
    // Sync screen again (`LibraryWindow::watch_device` → `load_device_contents` →
    // `load_sync`). That load first counts the changes of both directions on the Kobo: its
    // reply has not come yet.
    let kobo = DeviceInfo {
        name: "KOBOeReader".to_owned(),
        mount_point: "/Volumes/KOBOeReader".into(),
        key: Some(KEY.to_owned()),
        ..Default::default()
    };
    let applied = sync.apply_detected_devices(vec![kobo], false);
    assert!(
        applied.changed && applied.connected,
        "precondition: the Kobo came in"
    );
    let pending = sync.load_request(Some(library.clone()));
    assert_eq!(
        sync.shown_options(),
        None,
        "the Sync screen shows the defaults of Settings › E-readers as the options of the \
         Kobo before they load"
    );

    // The Sync screen shows "Options for this device" of the Kobo. The user turns "Merge
    // highlights, notes and words" off for this Kobo.
    if let Some(click) = sync.device_options_request(DeviceOption::Merge) {
        let Ok(stored) = actions::toggle_device_option(&backend, &click) else {
            panic!("toggle_device_option failed");
        };
        let _ = sync.apply_device_options(&click, stored);
    }

    // The load of the connect comes now.
    let Ok(loaded) = actions::load_sync(&backend, &pending) else {
        panic!("load_sync failed");
    };
    sync.apply_load(&pending, loaded);

    let Some(stored) = backend.own.lock().get(KEY).copied() else {
        panic!("the Kobo lost its own options");
    };
    assert_eq!(
        (stored.convert_to_kepub, stored.skip_finished_when_reopened),
        (own.convert_to_kepub, own.skip_finished_when_reopened),
        "one click on \"Merge\" of a Kobo that just connected wrote the defaults of Settings › \
         E-readers over the Kobo's own options: KEPUB went on and \"Keep finished books\" went \
         off ({stored:?}), because the Sync screen kept the options of no device when the Kobo \
         came, until the load of its own options ends"
    );
    assert_eq!(
        sync.shown_options(),
        Some(own),
        "after the load, the Sync screen shows the own options of the Kobo"
    );
}
