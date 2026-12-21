//! A reload of the libraries (for example after "Connect" of a reading service on the Sync
//! screen, a change of the libraries in another window, or a new version of the data of the
//! other Mac) does not put the defaults of Settings › E-readers into the options of the
//! connected device. Else the next click on one option of the device on the Sync screen
//! writes the defaults over the device's own options.
//!
//! The test drives the calls of the desktop adapters in their order:
//! `LibraryWindow::load_sync` (`crates/ryn-ui/src/sync/screen.rs`), then
//! `LibraryWindow::reload_libraries` (`crates/ryn-ui/src/library/actions.rs`), whose reply
//! runs `ViewState::apply_libraries`, then a click on an option of the Sync screen, while the
//! `load_sync` that `run_library_loads` starts after the reload still counts the changes of
//! the device (`sync_counts` reads the device and the library).

use std::collections::HashMap;
use std::sync::Mutex;

use ryn_api::{ApiResult, DeviceInfo, DeviceOptions, LibraryId, LibraryInfo, PartialBackend};
use ryn_view::state::ViewState;
use ryn_view::sync::actions::{device_options_of, load_sync, toggle_device_option};
use ryn_view::sync::state::DeviceOption;

const KEY: &str = "kobo:1";

/// A backend that keeps the defaults of Settings › E-readers and the own options of each
/// device, as the core does (`device_options`, `device_options_for`).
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
fn a_reload_of_the_libraries_does_not_put_the_defaults_into_the_device_options() {
    // The Kobo has its own options: no KEPUB, and "Keep finished books" on. The defaults of
    // Settings › E-readers are the defaults of the app (KEPUB on, "Keep finished books" off).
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

    // The library window shows "main", the Kobo is connected, and the Sync screen loads its
    // options.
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

    // On the Sync screen, the user connects Goodreads: "Connect", then the browser, then the
    // button again. `apply_connect_finished` asks for `reload_libraries`. Its reply carries
    // the defaults of Settings › E-readers (`library::actions::reload_libraries`), and the
    // window gives them to `ViewState::apply_libraries`.
    let Ok(defaults) = device_options_of(&backend, None) else {
        panic!("the defaults of Settings › E-readers");
    };
    let _loads = state.apply_libraries(
        vec![LibraryInfo {
            id: library.clone(),
            name: "Main".to_owned(),
            data_folder: "/Users/reader/Readwyn/main".into(),
        }],
        Ok(Vec::new()),
        defaults,
    );

    // The window then starts `load_sync` again (`run_library_loads`, then
    // `load_device_contents`). While it counts the changes of the Kobo, the user turns
    // "Merge highlights, notes and words" off for this Kobo.
    let Some(request) = state.sync.device_options_request(DeviceOption::Merge) else {
        panic!("the options of the Kobo show");
    };
    assert_eq!(
        request.key.as_deref(),
        Some(KEY),
        "the click is for the Kobo"
    );
    let Ok(applied) = toggle_device_option(&backend, &request) else {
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
}
