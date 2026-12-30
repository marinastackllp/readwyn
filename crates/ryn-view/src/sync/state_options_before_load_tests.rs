use std::collections::HashMap;

use parking_lot::Mutex;
use ryn_api::{ApiResult, DeviceInfo, DeviceOptions, LibraryId, PartialBackend};

use super::{DeviceOption, SyncState};
use crate::open_stores::OpenStores;
use crate::sync::actions;

const KEY: &str = "kobo:1";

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

    if let Some(click) = sync.device_options_request(DeviceOption::Merge) {
        let Ok(stored) = actions::begin_device_option(
            &OpenStores::default(),
            &Default::default(),
            click.clone(),
        )
        .run(&backend)
        .unwrap() else {
            panic!("toggle_device_option failed");
        };
        let _ = sync.apply_device_options(&click, stored);
    }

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
