use std::path::PathBuf;

use parking_lot::Mutex;
use ryn_api::{
    ApiError, ApiResult, BookId, ChangeCount, DeviceContents, DeviceInfo, DeviceKind,
    DeviceOptions, KnownDevice, LibraryId, LibraryInfo, OnDeviceConnect, PartialBackend,
    RegisteredDevice, SyncCounts, SyncDirection, SyncRecord, Timestamp,
};
use ryn_view::library::card::{CardSection, card_sections};
use ryn_view::settings::actions::{
    confirmed, load_ereaders, save_name, set_device_options, set_on_device_connect,
};
use ryn_view::settings::state::{Confirm, ConfirmRun, Editing, NameSave, SettingsState};
use ryn_view::state::ViewState;
use ryn_view::sync::device_well;

const KEY: &str = "kobo:mine";

fn novels() -> LibraryId {
    LibraryId("novels".into())
}

fn mount() -> PathBuf {
    PathBuf::from("/Volumes/KOBOeReader")
}

fn kobo() -> DeviceInfo {
    DeviceInfo {
        name: "KOBOeReader".into(),
        model: Some("Kobo Clara 2E".into()),
        mount_point: mount(),
        id: Some("mine".into()),
        key: Some(KEY.into()),
        kind: DeviceKind::Kobo,
        ..Default::default()
    }
}

fn new_kobo() -> DeviceInfo {
    DeviceInfo {
        id: None,
        key: None,
        ..kobo()
    }
}

struct Records {
    known: Mutex<Vec<KnownDevice>>,
    registered: Mutex<Option<RegisteredDevice>>,
    plugged: Mutex<Vec<DeviceInfo>>,
    recent: Mutex<Vec<SyncRecord>>,
    options: Mutex<DeviceOptions>,
    on_connect: Mutex<OnDeviceConnect>,
    reads: Mutex<Vec<&'static str>>,
    failing: Mutex<Vec<&'static str>>,
}

impl Records {
    fn new() -> Records {
        Records {
            known: Mutex::new(vec![KnownDevice {
                key: KEY.into(),
                name: "Sid’s Kobo".into(),
                custom_name: Some("Sid’s Kobo".into()),
                model: Some("Kobo Clara 2E".into()),
                volume: "KOBOeReader".into(),
                art: None,
                first_synced: Timestamp(1_700_000_000_000),
                last_synced: Some(Timestamp(1_700_000_000_000)),
                books: 5,
                connected: None,
            }]),
            registered: Mutex::new(Some(RegisteredDevice {
                key: KEY.into(),
                model: Some("Kobo Clara 2E".into()),
                volume: "KOBOeReader".into(),
                first_seen: Timestamp(1_700_000_000_000),
            })),
            plugged: Mutex::new(vec![kobo()]),
            recent: Mutex::new(vec![SyncRecord {
                at: Timestamp(1_700_000_000_000),
                peer: KEY.into(),
                name: "Sid’s Kobo".into(),
                direction: Some(SyncDirection::FromDevice),
                changes: 3,
                unticked: 0,
                left_out: 0,
            }]),
            options: Mutex::new(DeviceOptions::default()),
            on_connect: Mutex::new(OnDeviceConnect::default()),
            reads: Mutex::new(Vec::new()),
            failing: Mutex::new(Vec::new()),
        }
    }

    fn read(&self, call: &'static str) -> ApiResult<()> {
        self.reads.lock().push(call);
        if self.failing.lock().contains(&call) {
            return Err(ApiError::other(format!("{call} cannot be read")));
        }
        Ok(())
    }
}

impl PartialBackend for Records {
    fn known_devices(&self) -> ApiResult<Vec<KnownDevice>> {
        self.read("known_devices")?;
        let plugged = self.plugged.lock();
        let mut known = self.known.lock().clone();
        for record in &mut known {
            record.connected = plugged
                .iter()
                .find(|d| d.key.as_deref() == Some(record.key.as_str()))
                .map(|d| d.mount_point.clone());
        }
        Ok(known)
    }

    fn rename_device(&self, key: &str, name: Option<&str>) -> ApiResult<()> {
        for record in self.known.lock().iter_mut().filter(|k| k.key == key) {
            record.custom_name = name.map(str::to_owned);
            record.name = name.unwrap_or("Kobo Clara 2E").to_owned();
        }
        for record in self.recent.lock().iter_mut().filter(|r| r.peer == key) {
            record.name = name.unwrap_or("Kobo Clara 2E").to_owned();
        }
        Ok(())
    }

    fn forget_device(&self, key: &str) -> ApiResult<()> {
        self.known.lock().retain(|k| k.key != key);
        self.recent.lock().retain(|r| r.peer != key);
        let mut registered = self.registered.lock();
        if registered.as_ref().is_some_and(|r| r.key == key) {
            *registered = None;
        }
        Ok(())
    }

    fn device_books(&self, _: &LibraryId) -> ApiResult<DeviceContents> {
        self.read("device_books")?;
        Ok(DeviceContents {
            in_library: vec![BookId(1)],
            registered: self.registered.lock().clone(),
            ..Default::default()
        })
    }

    fn device_options(&self) -> ApiResult<DeviceOptions> {
        self.read("device_options")?;
        Ok(*self.options.lock())
    }

    fn device_options_for(&self, _: &str) -> ApiResult<DeviceOptions> {
        self.read("device_options_for")?;
        Ok(*self.options.lock())
    }

    fn set_device_options(&self, options: DeviceOptions) -> ApiResult<()> {
        *self.options.lock() = options;
        Ok(())
    }

    fn sync_counts(&self, _: &LibraryId, _: &std::path::Path) -> ApiResult<SyncCounts> {
        self.read("sync_counts")?;
        let changes = if self.options.lock().skip_finished_when_reopened {
            0
        } else {
            3
        };
        Ok(SyncCounts {
            from_device: ChangeCount {
                changes,
                books: changes.min(1),
            },
            ..SyncCounts::default()
        })
    }

    fn set_on_device_connect(&self, action: OnDeviceConnect) -> ApiResult<()> {
        *self.on_connect.lock() = action;
        Ok(())
    }

    fn recent_syncs(&self, _: &LibraryId, _: u32) -> ApiResult<Vec<SyncRecord>> {
        self.read("recent_syncs")?;
        Ok(self.recent.lock().clone())
    }

    fn detect_devices(&self) -> ApiResult<Vec<DeviceInfo>> {
        Ok(self.plugged.lock().clone())
    }
}

fn library_window(backend: &Records) -> ViewState {
    let mut state = ViewState::default();
    state.library.libraries = vec![LibraryInfo {
        id: novels(),
        name: "Novels".into(),
        data_folder: PathBuf::from("/libraries/Novels"),
    }];
    state.library.current = Some(novels());
    device_check(&mut state, backend);
    state
}

fn device_check(state: &mut ViewState, backend: &Records) {
    let found = ryn_view::sync::actions::detect_devices(backend);
    let applied = state.sync.apply_detected_devices(found, false);
    if !applied.changed {
        return;
    }
    let library = state.library.current.clone();
    let request = state.sync.load_request(library.clone());
    let Ok(loaded) = ryn_view::sync::actions::load_sync(backend, &request) else {
        panic!("load_sync failed");
    };
    state.sync.apply_load(&request, loaded);
    if let Some(request) = state.sync.device_contents_request(library) {
        let Ok(contents) = ryn_view::sync::actions::load_device_contents(backend, &request.library)
        else {
            panic!("load_device_contents failed");
        };
        state.sync.apply_device_contents(&request, contents);
    }
}

fn ereaders_changed(state: &mut ViewState, backend: &Records) {
    let request = state.ereaders_changed_request();
    let reply = ryn_view::server::actions::load_ereaders_changed(backend, &request);
    state.apply_ereaders_changed(&request, reply);
}

fn options_changed(state: &mut ViewState, backend: &Records) {
    let key = state.ereader_options_request();
    let Ok(options) = ryn_view::server::actions::load_ereader_options(backend, key.as_deref())
    else {
        panic!("load_ereader_options failed");
    };
    if state
        .apply_ereader_options(key.as_deref(), options)
        .load_sync
    {
        let request = state.sync.load_request(state.library.current.clone());
        let Ok(loaded) = ryn_view::sync::actions::load_sync(backend, &request) else {
            panic!("load_sync failed");
        };
        state.sync.apply_load(&request, loaded);
    }
}

fn from_device_changes(state: &ViewState) -> Option<u32> {
    state
        .sync
        .counts_of(&mount())
        .map(|counts| counts.from_device.changes)
}

fn settings_load(settings: &mut SettingsState, backend: &Records) {
    let request = settings.ereaders_request();
    let Ok(reply) = load_ereaders(backend) else {
        panic!("load_ereaders failed");
    };
    settings.apply_ereaders(&request, reply);
}

fn settings_window(backend: &Records) -> SettingsState {
    let mut settings = SettingsState::default();
    settings_load(&mut settings, backend);
    settings
}

fn rename_in_settings(backend: &Records, name: &str) {
    let mut settings = settings_window(backend);
    settings.editing = Some(Editing::Ereader(KEY.into()));
    let NameSave::Save(request) = settings.begin_save_name(name) else {
        panic!("the name saves");
    };
    let Ok(saved) = save_name(backend, &request) else {
        panic!("save_name failed");
    };
    assert!(
        saved.reload().publish.is_some(),
        "the Settings window tells the other windows"
    );
}

fn card_title(state: &ViewState) -> Option<String> {
    card_sections(state).into_iter().find_map(|s| match s {
        CardSection::Device { title, .. } => Some(title),
        CardSection::NoDevice { line } => Some(line),
        _ => None,
    })
}

fn sync_title(state: &ViewState) -> String {
    let Some(device) = state.sync.device() else {
        panic!("the Kobo shows on the Sync screen");
    };
    device_well(
        device,
        state.sync.registered(),
        state.sync.known_of(device),
        state.sync.waiting_for_eject(),
    )
    .title
}

fn your_devices(state: &ViewState) -> Vec<String> {
    state.sync.known.iter().map(|k| k.name.clone()).collect()
}

fn ereaders(settings: &SettingsState) -> Vec<(String, bool)> {
    settings
        .ereaders
        .iter()
        .map(|k| (k.name.clone(), k.connected.is_some()))
        .collect()
}

#[test]
fn a_rename_in_settings_shows_at_once_on_the_sync_screen_and_the_device_card() {
    let backend = Records::new();
    let mut state = library_window(&backend);
    assert_eq!(sync_title(&state), "Sid’s Kobo");

    let mut settings = settings_window(&backend);
    settings.editing = Some(Editing::Ereader(KEY.into()));
    let NameSave::Save(request) = settings.begin_save_name("Reading Kobo") else {
        panic!("the name saves");
    };
    let Ok(saved) = save_name(&backend, &request) else {
        panic!("save_name failed");
    };
    let reload = saved.reload();
    assert!(
        reload.publish.is_some(),
        "the Settings window tells the other windows"
    );
    ereaders_changed(&mut state, &backend);

    assert_eq!(
        sync_title(&state),
        "Reading Kobo",
        "the Sync screen keeps the old name of the Kobo after the rename in Settings"
    );
    assert_eq!(
        card_title(&state).as_deref(),
        Some("Reading Kobo"),
        "the device card keeps the old name of the Kobo after the rename in Settings"
    );
    assert_eq!(
        your_devices(&state),
        ["Reading Kobo"],
        "\"Your e-readers\" keeps the old name of the Kobo after the rename in Settings"
    );
}

#[test]
fn a_forget_in_settings_drops_the_record_at_once_from_the_sync_screen_and_the_device_card() {
    let backend = Records::new();
    let mut state = library_window(&backend);
    assert_eq!(sync_title(&state), "Sid’s Kobo");
    assert!(state.sync.registered().is_some());

    let mut settings = settings_window(&backend);
    settings.confirm = Some(Confirm::ForgetEreader {
        key: KEY.into(),
        name: "Sid’s Kobo".into(),
    });
    let Some(ConfirmRun::Call(call)) = settings.begin_confirmed() else {
        panic!("the alert forgets the Kobo");
    };
    let Ok(done) = confirmed(&backend, &call) else {
        panic!("confirmed failed");
    };
    assert!(
        done.reload().publish.is_some(),
        "the Settings window tells the other windows"
    );
    ereaders_changed(&mut state, &backend);

    assert!(
        state.sync.known_of(&kobo()).is_none(),
        "the Sync screen keeps the server's record of the forgotten Kobo"
    );
    assert!(
        state.sync.registered().is_none(),
        "the Sync screen keeps the library's record of the forgotten Kobo, with its \
         \"syncing since\""
    );
    assert_eq!(
        sync_title(&state),
        "Kobo Clara 2E",
        "the Sync screen names the forgotten Kobo with the name that I gave it"
    );
    assert_eq!(
        card_title(&state).as_deref(),
        Some("Kobo Clara 2E"),
        "the device card names the forgotten Kobo with the name that I gave it"
    );
    assert!(
        your_devices(&state).is_empty(),
        "\"Your e-readers\" still lists the forgotten Kobo"
    );

    backend.plugged.lock().clear();
    device_check(&mut state, &backend);
    let line = card_title(&state).unwrap_or_default();
    assert!(
        !line.contains("Sid’s Kobo"),
        "the device card names the forgotten Kobo as the device that synced last: {line:?}"
    );
}

#[test]
fn settings_ereaders_follows_the_device_checks_while_the_tab_is_open() {
    let backend = Records::new();
    let mut state = library_window(&backend);
    let mut settings = settings_window(&backend);
    assert_eq!(ereaders(&settings), [("Sid’s Kobo".to_owned(), true)]);

    backend.plugged.lock().clear();
    device_check(&mut state, &backend);
    settings.apply_detected_devices(state.sync.devices.clone());
    assert_eq!(
        ereaders(&settings),
        [("Sid’s Kobo".to_owned(), false)],
        "Settings › E-readers still says \"Connected\" after the Kobo was unplugged"
    );

    backend.plugged.lock().push(kobo());
    device_check(&mut state, &backend);
    settings.apply_detected_devices(state.sync.devices.clone());
    assert_eq!(
        ereaders(&settings),
        [("Sid’s Kobo".to_owned(), true)],
        "Settings › E-readers does not say \"Connected\" after the Kobo was plugged in"
    );

    let asked = settings.ereaders_request();
    let Ok(late) = load_ereaders(&backend) else {
        panic!("load_ereaders failed");
    };
    backend.plugged.lock().clear();
    device_check(&mut state, &backend);
    settings.apply_detected_devices(state.sync.devices.clone());
    settings.apply_ereaders(&asked, late);
    assert_eq!(
        ereaders(&settings),
        [("Sid’s Kobo".to_owned(), false)],
        "a late load of Settings › E-readers says \"Connected\" for the unplugged Kobo"
    );
}

#[test]
fn an_option_change_in_settings_reads_only_the_options_in_the_library_window() {
    let backend = Records::new();
    let mut state = library_window(&backend);
    backend.reads.lock().clear();

    let options = DeviceOptions {
        convert_to_kepub: false,
        ..DeviceOptions::default()
    };
    assert!(set_device_options(&backend, options).is_ok());
    options_changed(&mut state, &backend);

    assert_eq!(
        state.sync.shown_options(),
        Some(options),
        "the Sync screen shows the options before the change"
    );
    // If the library is on another computer, a count of the changes and a read of the contents each
    // send a copy of the device.
    let reads = backend.reads.lock().clone();
    assert_eq!(
        reads,
        ["device_options_for"],
        "an option change reads more than the options"
    );
}

fn card_line(state: &ViewState) -> Option<String> {
    card_sections(state).into_iter().find_map(|s| match s {
        CardSection::Device { line, .. } => Some(line),
        _ => None,
    })
}

#[test]
fn a_default_that_changes_the_counts_of_a_device_without_a_key_loads_the_counts_again() {
    let backend = Records::new();
    *backend.plugged.lock() = vec![new_kobo()];
    let mut state = library_window(&backend);
    assert_eq!(from_device_changes(&state), Some(3));
    let before = card_line(&state);
    backend.reads.lock().clear();

    let options = DeviceOptions {
        skip_finished_when_reopened: true,
        ..DeviceOptions::default()
    };
    assert!(set_device_options(&backend, options).is_ok());
    options_changed(&mut state, &backend);

    assert_eq!(state.sync.shown_options(), Some(options));
    assert_eq!(
        from_device_changes(&state),
        Some(0),
        "the Sync screen counts the status, progress, and time of the finished book after \
         \"Keep finished books\" went on"
    );
    let not_in_library = state
        .sync
        .device_contents
        .as_ref()
        .map_or(0, |c| c.not_in_library.len());
    let line = ryn_view::sync::device_card_line(false, Some(SyncCounts::default()), not_in_library);
    assert_eq!(
        card_line(&state).as_deref(),
        Some(line.as_str()),
        "the device card keeps the count before the change: {before:?}"
    );
    assert!(
        backend.reads.lock().contains(&"sync_counts"),
        "the library window did not count the changes again"
    );
}

#[test]
fn a_change_of_when_an_ereader_connects_reads_only_the_options() {
    let backend = Records::new();
    *backend.plugged.lock() = vec![new_kobo()];
    let mut state = library_window(&backend);
    backend.reads.lock().clear();

    assert!(set_on_device_connect(&backend, OnDeviceConnect::Stay).is_ok());
    assert_eq!(*backend.on_connect.lock(), OnDeviceConnect::Stay);
    options_changed(&mut state, &backend);

    assert_eq!(state.sync.shown_options(), Some(DeviceOptions::default()));
    assert_eq!(from_device_changes(&state), Some(3));
    let reads = backend.reads.lock().clone();
    assert_eq!(
        reads,
        ["device_options"],
        "a change of \"When an e-reader connects\" reads more than the options"
    );
}

#[test]
fn a_new_load_of_settings_ereaders_shows_the_backends_connected_after_the_library_window_closed() {
    let backend = Records::new();
    let mut state = library_window(&backend);
    let mut settings = settings_window(&backend);

    backend.plugged.lock().clear();
    device_check(&mut state, &backend);
    settings.apply_detected_devices(state.sync.devices.clone());
    backend.plugged.lock().push(kobo());
    device_check(&mut state, &backend);
    settings.apply_detected_devices(state.sync.devices.clone());
    assert_eq!(ereaders(&settings), [("Sid’s Kobo".to_owned(), true)]);

    drop(state);
    backend.plugged.lock().clear();
    settings_load(&mut settings, &backend);
    assert_eq!(
        ereaders(&settings),
        [("Sid’s Kobo".to_owned(), false)],
        "Settings › E-readers says \"Connected\" for the unplugged Kobo after a new load"
    );

    backend.plugged.lock().push(kobo());
    settings_load(&mut settings, &backend);
    assert_eq!(
        ereaders(&settings),
        [("Sid’s Kobo".to_owned(), true)],
        "Settings › E-readers does not say \"Connected\" for the Kobo after a new load"
    );
}

#[test]
fn a_part_of_the_reload_after_a_rename_that_cannot_be_read_keeps_what_shows() {
    let backend = Records::new();
    let mut state = library_window(&backend);
    assert_eq!(state.sync.recent.len(), 1, "the sync with my Kobo shows");

    rename_in_settings(&backend, "Reading Kobo");
    backend.failing.lock().push("recent_syncs");
    ereaders_changed(&mut state, &backend);

    assert_eq!(
        sync_title(&state),
        "Reading Kobo",
        "the Sync screen keeps the old name of the Kobo"
    );
    assert_eq!(your_devices(&state), ["Reading Kobo"]);
    assert!(
        state.sync.registered().is_some(),
        "the Sync screen lost the library's record of the Kobo"
    );
    assert_eq!(
        state.sync.recent.len(),
        1,
        "the recent syncs went because the library window could not read them"
    );
}

#[test]
fn the_reload_after_a_rename_keeps_the_names_if_the_records_cannot_be_read() {
    let backend = Records::new();
    let mut state = library_window(&backend);

    rename_in_settings(&backend, "Reading Kobo");
    backend.failing.lock().push("known_devices");
    ereaders_changed(&mut state, &backend);

    assert_eq!(
        your_devices(&state),
        ["Sid’s Kobo"],
        "\"Your e-readers\" went because the library window could not read the records"
    );
    assert_eq!(
        sync_title(&state),
        "Sid’s Kobo",
        "the Sync screen lost the name of the Kobo"
    );
}
