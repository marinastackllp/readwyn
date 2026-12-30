use std::collections::HashMap;
use std::sync::Mutex;

use ryn_api::{ApiResult, DeviceInfo, DeviceOptions, LibraryId, LibraryInfo, PartialBackend};
use ryn_view::open_stores::OpenStores;
use ryn_view::state::ViewState;
use ryn_view::sync::actions::{begin_device_option, device_options_of, load_sync};
use ryn_view::sync::state::DeviceOption;

const KEY: &str = "kobo:1";

struct Options {
    defaults: Mutex<DeviceOptions>,
    own: Mutex<HashMap<String, DeviceOptions>>,
}

impl Options {
    fn own_of(&self, key: &str) -> Option<DeviceOptions> {
        let Ok(own) = self.own.lock() else {
            panic!("the lock of the own options");
        };
        own.get(key).copied()
    }

    fn defaults(&self) -> DeviceOptions {
        let Ok(defaults) = self.defaults.lock() else {
            panic!("the lock of the defaults");
        };
        *defaults
    }
}

impl PartialBackend for Options {
    fn device_options(&self) -> ApiResult<DeviceOptions> {
        Ok(self.defaults())
    }

    fn set_device_options(&self, options: DeviceOptions) -> ApiResult<()> {
        let Ok(mut defaults) = self.defaults.lock() else {
            panic!("the lock of the defaults");
        };
        *defaults = options;
        Ok(())
    }

    fn device_options_for(&self, key: &str) -> ApiResult<DeviceOptions> {
        Ok(self.own_of(key).unwrap_or_else(|| self.defaults()))
    }

    fn set_device_options_for(&self, key: &str, options: DeviceOptions) -> ApiResult<()> {
        let Ok(mut own) = self.own.lock() else {
            panic!("the lock of the own options");
        };
        own.insert(key.to_owned(), options);
        Ok(())
    }
}

#[test]
fn a_reload_of_the_libraries_puts_the_defaults_only_into_an_e_reader_without_own_options() {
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

    let mut state = ViewState::default();
    state.library.current = Some(library.clone());
    state.sync.devices = vec![DeviceInfo {
        name: "KOBOeReader".to_owned(),
        mount_point: "/Volumes/KOBOeReader".into(),
        key: Some(KEY.to_owned()),
        ..Default::default()
    }];
    let request = state.sync.load_request(Some(library.clone()));
    let Ok(loaded) = load_sync(&backend, &request) else {
        panic!("load_sync failed");
    };
    state.sync.apply_load(&request, loaded);
    assert_eq!(
        state.sync.device_options, own,
        "the Sync screen shows the own options of the Kobo"
    );

    let Ok(defaults) = device_options_of(&backend, None) else {
        panic!("the defaults of Settings › E-readers");
    };
    let libraries = vec![LibraryInfo {
        id: library.clone(),
        name: "Main".to_owned(),
        data_folder: "/Users/reader/Readwyn/main".into(),
    }];
    let _loads = state.apply_libraries(libraries.clone(), Ok(Vec::new()), Some(Ok(defaults)));

    let Some(request) = state.sync.device_options_request(DeviceOption::Merge) else {
        panic!("the options of the Kobo show");
    };
    assert_eq!(
        request.key.as_deref(),
        Some(KEY),
        "the click is for the Kobo"
    );
    let Ok(applied) =
        begin_device_option(&OpenStores::default(), &Default::default(), request.clone())
            .run(&backend)
            .unwrap()
    else {
        panic!("toggle_device_option failed");
    };
    let _follow_up = state.sync.apply_device_options(&request, applied);

    assert_eq!(
        backend.own_of(KEY),
        Some(DeviceOptions {
            merge: false,
            ..own
        }),
        "one click on \"Merge\" of the Kobo wrote the defaults of Settings › E-readers \
         over the Kobo's own options: \"Keep finished books\" went off and KEPUB went on, \
         because the reply of reload_libraries (ViewState::apply_libraries) put the defaults \
         into the options of the connected device"
    );

    state.sync.devices[0].key = None;
    let _loads = state.apply_libraries(libraries, Ok(Vec::new()), Some(Ok(defaults)));
    assert_eq!(
        state.sync.shown_options(),
        Some(defaults),
        "an e-reader before its first sync shows the defaults"
    );
}
