//! A change in Settings › E-readers keeps the own options of the connected device on the
//! Sync screen. The next click on an option of the device writes only that option.

use std::collections::HashMap;

use parking_lot::Mutex;
use ryn_api::{ApiResult, DeviceInfo, DeviceOptions, LibraryId, OnDeviceConnect, PartialBackend};

use crate::state::ViewState;
use crate::sync::state::DeviceOption;

const KEY: &str = "kobo:1";

/// A backend that keeps the defaults of Settings › E-readers and the own options of each
/// device, as the core does (`device_options`, `device_options_for`).
struct Options {
    defaults: Mutex<DeviceOptions>,
    own: Mutex<HashMap<String, DeviceOptions>>,
    on_connect: Mutex<OnDeviceConnect>,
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

    fn set_on_device_connect(&self, action: OnDeviceConnect) -> ApiResult<()> {
        *self.on_connect.lock() = action;
        Ok(())
    }
}

#[test]
fn a_settings_change_does_not_put_the_defaults_into_the_device_options() {
    // The Kobo has its own options: no KEPUB, and "Keep finished books" on. The defaults of
    // Settings › E-readers are the defaults of the app.
    let own = DeviceOptions {
        skip_finished_when_reopened: true,
        convert_to_kepub: false,
        merge: true,
        kindle_content_type: ryn_api::KindleContentType::Ebok,
    };
    let backend = Options {
        defaults: Mutex::new(DeviceOptions::default()),
        own: Mutex::new(HashMap::from([(KEY.to_owned(), own)])),
        on_connect: Mutex::new(OnDeviceConnect::default()),
    };
    let library = LibraryId("main".to_owned());

    // The Kobo is connected, and the Sync screen loads its options.
    let mut state = ViewState::default();
    state.sync.devices = vec![DeviceInfo {
        name: "KOBOeReader".to_owned(),
        mount_point: "/Volumes/KOBOeReader".into(),
        key: Some(KEY.to_owned()),
        ..Default::default()
    }];
    let request = state.sync.load_request(Some(library.clone()));
    let Ok(loaded) = crate::sync::actions::load_sync(&backend, &request) else {
        panic!("load_sync failed");
    };
    state.sync.apply_load(&request, loaded);
    assert_eq!(
        state.sync.device_options, own,
        "the Sync screen shows the own options of the Kobo"
    );

    // In the Settings window, the user changes "When an e-reader connects". The Settings
    // window publishes `Change::EreaderOptions`, and the library window reads the options
    // again (`ryn-ui/src/server/mod.rs`, `Change::EreaderOptions`).
    assert!(
        crate::settings::actions::set_on_device_connect(&backend, OnDeviceConnect::Stay).is_ok()
    );
    let key = state.ereader_options_request();
    let Ok(options) = crate::server::actions::load_ereader_options(&backend, key.as_deref()) else {
        panic!("load_ereader_options failed");
    };
    state.apply_ereader_options(key.as_deref(), options);

    // Back in the library window, still on the Sync screen, the user turns "Merge
    // highlights, notes and words" off for this Kobo.
    let Some(request) = state.sync.device_options_request(DeviceOption::Merge) else {
        panic!("the options of the Kobo show");
    };
    assert_eq!(request.key.as_deref(), Some(KEY));
    let Ok(applied) = crate::sync::actions::toggle_device_option(&backend, &request) else {
        panic!("toggle_device_option failed");
    };
    state.sync.apply_device_options(&request, applied);

    let stored = backend.own.lock().get(KEY).copied();
    assert_eq!(
        stored,
        Some(DeviceOptions {
            merge: false,
            ..own
        }),
        "the click on one option of the Kobo wrote the defaults of Settings › E-readers over \
         the Kobo's own options: \"Keep finished books\" went off and KEPUB went on, because \
         the change in Settings put the defaults into the options of the connected device"
    );
}
