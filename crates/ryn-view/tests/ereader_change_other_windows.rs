//! A change of an e-reader in one window shows at once in every window that shows the
//! e-reader. After I rename my Kobo in Settings › E-readers, the Sync screen, the device
//! card, and "Your e-readers" of the library window name it with the new name. After I forget
//! it, they show no record of it: no name that I gave it, no "syncing since", and no "Last:
//! Sid’s Kobo". And while Settings › E-readers is open, its "Connected" follows the checks
//! for devices of the library window: it goes when I unplug the Kobo, and comes when I plug
//! it in again. An option changes no name and no record: the library window reads only the
//! options again, and the change counts too if the option changes what they count ("Keep
//! finished books", or "Merge highlights, notes and words") for the device that it shows.
//! A new load of the tab shows the "Connected" of the backend, and a part of the reload
//! that the backend cannot read keeps what shows.
//!
//! The test drives the calls of the desktop adapters in their order: the Settings window
//! saves the name or forgets the device (`SettingsWindow::run_reload`) and publishes
//! `Change::Ereaders` (`Change::EreaderOptions` for an option); the library window loads
//! again what the Sync screen and the device card show (`LibraryWindow::on_shared_change`,
//! `crates/ryn-ui/src/server/mod.rs`). The
//! check for devices of the library window (`LibraryWindow::watch_device`) publishes
//! `Change::Devices` with the devices that it found, and the Settings window marks its
//! e-readers (`SettingsWindow::on_change`).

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

/// My Kobo, after its first sync: it has its device ID and its key.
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

/// A Kobo that never synced: it has no key yet, and takes the defaults of Settings ›
/// E-readers.
fn new_kobo() -> DeviceInfo {
    DeviceInfo {
        id: None,
        key: None,
        ..kobo()
    }
}

/// A backend that keeps the server's record of my Kobo (`known_devices`) and the library's
/// record of it (`device_books`), with a rename and a forget in every library, as the core
/// does (`docs/features.md` row 7).
struct Records {
    known: Mutex<Vec<KnownDevice>>,
    registered: Mutex<Option<RegisteredDevice>>,
    /// The devices that are plugged in.
    plugged: Mutex<Vec<DeviceInfo>>,
    /// The applied syncs of the library: one with my Kobo.
    recent: Mutex<Vec<SyncRecord>>,
    /// The options of Settings › E-readers. My Kobo has no options of its own.
    options: Mutex<DeviceOptions>,
    /// "When an e-reader connects" of Settings › E-readers.
    on_connect: Mutex<OnDeviceConnect>,
    /// The reads of the backend, in their order.
    reads: Mutex<Vec<&'static str>>,
    /// The reads that fail.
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

    /// Notes the read `call`, and fails it if it fails now.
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
            // The finished book whose status, progress, and time the counts hold.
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

    /// I opened a finished book on my Kobo again: its status, progress, and time are 3
    /// changes Device → Readwyn, unless "Keep finished books" is on (`docs/features.md` row
    /// 7). The counts take the options of Settings › E-readers, as the core does for a
    /// device without options of its own.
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

/// The library window of "Novels" after the check for devices found my Kobo, and after it
/// loaded what the Sync screen and the device card show
/// (`LibraryWindow::load_device_contents`).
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

/// One check for devices of the library window (`LibraryWindow::watch_device`): if the
/// list changed, it loads the Sync screen and the contents of the device.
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

/// The library window hears `Change::Ereaders` from the Settings window after a rename or a
/// forget (`LibraryWindow::on_shared_change`). The reload gives no error: a part that the
/// backend cannot read keeps what shows.
fn ereaders_changed(state: &mut ViewState, backend: &Records) {
    let request = state.ereaders_changed_request();
    let reply = ryn_view::server::actions::load_ereaders_changed(backend, &request);
    state.apply_ereaders_changed(&request, reply);
}

/// The library window hears `Change::EreaderOptions` from the Settings window after a
/// change of the e-reader options, or of the action when an e-reader connects
/// (`LibraryWindow::on_shared_change`). If the options change what the Sync screen counts,
/// the library window loads the Sync screen again (`LibraryWindow::load_sync`).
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

/// The changes Device → Readwyn that the Sync screen counts with my Kobo.
fn from_device_changes(state: &ViewState) -> Option<u32> {
    state
        .sync
        .counts_of(&mount())
        .map(|counts| counts.from_device.changes)
}

/// Settings › E-readers loads its list (`SettingsWindow::load_ereaders`).
fn settings_load(settings: &mut SettingsState, backend: &Records) {
    let request = settings.ereaders_request();
    let Ok(reply) = load_ereaders(backend) else {
        panic!("load_ereaders failed");
    };
    settings.apply_ereaders(&request, reply);
}

/// Settings › E-readers after it loaded its list.
fn settings_window(backend: &Records) -> SettingsState {
    let mut settings = SettingsState::default();
    settings_load(&mut settings, backend);
    settings
}

/// In Settings › E-readers, I rename my Kobo `name` (`SettingsWindow::save_name`). The
/// Settings window tells the other windows.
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

/// What the device card of the sidebar names: the device, or the device that synced last.
fn card_title(state: &ViewState) -> Option<String> {
    card_sections(state).into_iter().find_map(|s| match s {
        CardSection::Device { title, .. } => Some(title),
        CardSection::NoDevice { line } => Some(line),
        _ => None,
    })
}

/// The title of the device box of the Sync screen (`LibraryWindow::device_well`).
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

/// The names of "Your e-readers" of the Sync screen.
fn your_devices(state: &ViewState) -> Vec<String> {
    state.sync.known.iter().map(|k| k.name.clone()).collect()
}

/// The names of Settings › E-readers, each with its "Connected".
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

    // In Settings › E-readers, I rename my Kobo "Reading Kobo" (`SettingsWindow::save_name`).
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

    // In Settings › E-readers, I choose "Forget…" for my Kobo, and confirm.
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

    // I eject the Kobo: the card names no device that synced last.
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

    // While Settings › E-readers is open, I unplug the Kobo. The check for devices of the
    // library window finds no device, and tells the Settings window.
    backend.plugged.lock().clear();
    device_check(&mut state, &backend);
    settings.apply_detected_devices(state.sync.devices.clone());
    assert_eq!(
        ereaders(&settings),
        [("Sid’s Kobo".to_owned(), false)],
        "Settings › E-readers still says \"Connected\" after the Kobo was unplugged"
    );

    // I plug it in again.
    backend.plugged.lock().push(kobo());
    device_check(&mut state, &backend);
    settings.apply_detected_devices(state.sync.devices.clone());
    assert_eq!(
        ereaders(&settings),
        [("Sid’s Kobo".to_owned(), true)],
        "Settings › E-readers does not say \"Connected\" after the Kobo was plugged in"
    );

    // A load of the list that the tab asked for before the unplug, and that comes after it,
    // does not bring "Connected" back.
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

    // In Settings › E-readers, I turn "Convert to KEPUB" off
    // (`SettingsWindow::set_device_options`). My Kobo has no options of its own: it takes
    // them.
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
    // With the library on another computer, a count of the changes and a read of the
    // contents of the device each send a copy of the device.
    let reads = backend.reads.lock().clone();
    assert_eq!(
        reads,
        ["device_options_for"],
        "an option change reads more than the options"
    );
}

/// The line of the device card under the name of the device.
fn card_line(state: &ViewState) -> Option<String> {
    card_sections(state).into_iter().find_map(|s| match s {
        CardSection::Device { line, .. } => Some(line),
        _ => None,
    })
}

#[test]
fn a_default_that_changes_the_counts_of_a_device_without_a_key_loads_the_counts_again() {
    let backend = Records::new();
    // My Kobo never synced: it has no key, and takes the defaults of Settings › E-readers.
    *backend.plugged.lock() = vec![new_kobo()];
    let mut state = library_window(&backend);
    assert_eq!(from_device_changes(&state), Some(3));
    let before = card_line(&state);
    backend.reads.lock().clear();

    // In Settings › E-readers, I turn "Keep finished books" on
    // (`SettingsWindow::set_device_options`).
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

    // In Settings › E-readers, I choose "Stay where I am" under "When an e-reader
    // connects". It changes no option, and no count.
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

    // While Settings › E-readers is open, I unplug the Kobo and plug it in again. The
    // library window tells the Settings window each time.
    backend.plugged.lock().clear();
    device_check(&mut state, &backend);
    settings.apply_detected_devices(state.sync.devices.clone());
    backend.plugged.lock().push(kobo());
    device_check(&mut state, &backend);
    settings.apply_detected_devices(state.sync.devices.clone());
    assert_eq!(ereaders(&settings), [("Sid’s Kobo".to_owned(), true)]);

    // I close the library window: nothing checks for devices now. I unplug the Kobo, and
    // Settings › E-readers loads its list again.
    drop(state);
    backend.plugged.lock().clear();
    settings_load(&mut settings, &backend);
    assert_eq!(
        ereaders(&settings),
        [("Sid’s Kobo".to_owned(), false)],
        "Settings › E-readers says \"Connected\" for the unplugged Kobo after a new load"
    );

    // I plug it in again, and the list loads again.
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

    // I rename my Kobo in Settings › E-readers. The library window cannot read the recent
    // syncs now.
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

    // I rename my Kobo in Settings › E-readers. The library window cannot read the server's
    // records of the devices now.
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
