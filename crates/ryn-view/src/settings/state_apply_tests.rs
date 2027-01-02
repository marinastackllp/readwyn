use ryn_api::server::Target;
use ryn_api::{JobId, LinkState};

use super::*;

fn another(address: &str) -> Connection {
    Connection {
        target: Target::AnotherMac {
            address: address.into(),
        },
        state: LinkState::Connected,
        name: "Sid’s iMac".into(),
        level: Some(Level::Reading),
        message: None,
        asked_for: None,
        headless: false,
        pairing_number: None,
        sent_nothing: false,
        refused_pin: None,
        guest_sees: Default::default(),
        server_id: None,
    }
}

fn job(id: u64, state: JobState) -> Job {
    Job {
        id: JobId(id),
        kind: JobKind::Compact,
        library: LibraryId("lib".into()),
        state,
        done: 0,
        total: 0,
        percent: 0,
        current: None,
        step: None,
        seconds_left: None,
        message: None,
        warnings: Vec::new(),
        problem_books: 0,
        device: None,
    }
}

fn mac(id: &str, name: &str) -> PairedMac {
    PairedMac {
        id: id.into(),
        name: name.into(),
        level: Level::Reading,
        connected: false,
        last_connected: None,
        paired_at: Timestamp(0),
    }
}

#[test]
fn the_same_connection_changes_nothing() {
    let mut state = SettingsState::default();
    let same = state.connection.clone();
    assert_eq!(state.apply_connection(same), None);
}

#[test]
fn a_connection_to_another_device_gives_its_address_and_loads_the_tab() {
    let mut state = SettingsState {
        choosing_another: true,
        ..SettingsState::default()
    };
    let applied = state.apply_connection(another("192.168.1.20:7313"));
    assert_eq!(
        applied,
        Some(ConnectionApplied {
            address: Some("192.168.1.20:7313".into()),
            other: true,
        })
    );
    assert!(state.connection.is_remote());
    assert!(!state.choosing_another);
    let mut waiting = another("192.168.1.20:7313");
    waiting.state = LinkState::Waiting;
    assert_eq!(
        state.apply_connection(waiting).map(|applied| applied.other),
        Some(false)
    );
}

#[test]
fn a_name_with_only_spaces_closes_the_edit() {
    let mut state = SettingsState {
        editing: Some(Editing::Ereader("kobo".into())),
        ..SettingsState::default()
    };
    assert_eq!(state.begin_save_name("   "), NameSave::Closed);
    assert_eq!(state.editing, None);
    assert_eq!(state.begin_save_name("Kobo"), NameSave::Nothing);
}

#[test]
fn a_saved_name_is_trimmed() {
    let mut state = SettingsState {
        editing: Some(Editing::NewLibrary),
        ..SettingsState::default()
    };
    assert_eq!(
        state.begin_save_name("  Comics "),
        NameSave::Save(NameRequest {
            editing: Editing::NewLibrary,
            name: "Comics".into(),
        })
    );
}

#[test]
fn the_name_of_another_library_is_not_saved() {
    let comics = LibraryId("comics".into());
    let library = |id: &LibraryId, name: &str| LibraryInfo {
        id: id.clone(),
        name: name.into(),
        data_folder: Default::default(),
    };
    for (editing, typed, saves) in [
        (Editing::NewLibrary, "kids", false),
        (Editing::NewLibrary, "Poetry", true),
        (Editing::Library(comics.clone()), "Kids", false),
        (Editing::Library(comics.clone()), "comics", true),
        (Editing::Ereader("kobo".into()), "Kids", true),
    ] {
        let mut state = SettingsState {
            libraries: vec![
                library(&comics, "Comics"),
                library(&LibraryId("kids".into()), "Kids"),
            ],
            editing: Some(editing.clone()),
            ..SettingsState::default()
        };
        let case = format!("{editing:?} as {typed:?}");
        assert_eq!(state.name_free(typed), saves, "{case}");
        let saved = state.begin_save_name(typed);
        assert_eq!(matches!(saved, NameSave::Save(_)), saves, "{case}");
        assert_eq!(state.editing.is_some(), !saves, "{case}: the field stays");
    }
}

#[test]
fn a_change_after_the_reads_of_a_load_loads_again() {
    for (reads, after_change, again) in [
        (false, true, false),
        (true, true, true),
        (true, false, false),
    ] {
        let mut state = SettingsState::default();
        let mark = state.begin_load("libraries", false).expect("the load");
        assert!(state.load_runs("libraries"));
        mark.store(reads, Ordering::SeqCst);
        let second = state.begin_load("libraries", after_change);
        assert!(second.is_none(), "one load at a time");
        assert_eq!(
            state.end_load("libraries"),
            again,
            "it reads already: {reads}, after a change: {after_change}"
        );
        assert!(!state.load_runs("libraries"));
        assert!(state.begin_load("libraries", false).is_some());
    }
}

#[test]
fn each_confirmed_alert_runs_only_its_own_call() {
    let id = || "7".to_owned();
    let name = || "A name".to_owned();
    let call = ConfirmRun::Call;
    for (confirm, run) in [
        (
            Confirm::RemoveDevice {
                id: id(),
                name: name(),
            },
            call(ConfirmCall::RemoveDevice(id())),
        ),
        (
            Confirm::RemoveReaderApp {
                id: id(),
                name: name(),
            },
            call(ConfirmCall::RemoveReaderApp(id())),
        ),
        (
            Confirm::ForgetEreader {
                key: id(),
                name: name(),
            },
            call(ConfirmCall::ForgetEreader(id())),
        ),
        (
            Confirm::RemoveDictionary {
                name: name(),
                size: None,
            },
            call(ConfirmCall::RemoveDictionary(name())),
        ),
        (
            Confirm::RemoveVoices {
                pack: id(),
                name: name(),
                size: 1,
            },
            call(ConfirmCall::RemoveVoicePack(id())),
        ),
        (
            Confirm::DisconnectService {
                id: id(),
                name: name(),
            },
            call(ConfirmCall::DisconnectService(id())),
        ),
        (Confirm::Disconnect { name: name() }, ConfirmRun::Disconnect),
        (
            Confirm::ForgetServer {
                id: id(),
                name: name(),
            },
            ConfirmRun::ForgetServer(id()),
        ),
        (Confirm::RemoveOffline, call(ConfirmCall::RemoveOffline)),
        (
            Confirm::RemoveMaterials { size: 1 },
            call(ConfirmCall::RemoveMaterials),
        ),
        (
            Confirm::DeleteLibrary {
                id: LibraryId(id()),
                name: name(),
                stats: None,
            },
            call(ConfirmCall::DeleteLibrary(LibraryId(id()))),
        ),
        (
            Confirm::RemoveScriptFont {
                script: ryn_api::Script::Tamil,
                title: name(),
                message: name(),
            },
            call(ConfirmCall::RemoveScriptFont(ryn_api::Script::Tamil)),
        ),
        (
            Confirm::ResetFile {
                file: ryn_api::DamagedFile::ServerKey,
            },
            call(ConfirmCall::ResetDamagedFile(
                ryn_api::DamagedFile::ServerKey,
            )),
        ),
    ] {
        let mut state = SettingsState {
            confirm: Some(confirm.clone()),
            ..SettingsState::default()
        };
        assert_eq!(state.begin_confirmed(), Some(run), "{confirm:?}");
        assert_eq!(state.confirm, None, "{confirm:?}");
        assert_eq!(state.begin_confirmed(), None, "{confirm:?}");
    }
}

#[test]
fn a_compaction_that_ended_asks_for_the_figures() {
    let mut state = SettingsState {
        jobs: vec![job(1, JobState::Running)],
        ..SettingsState::default()
    };
    assert!(!state.apply_jobs(vec![job(1, JobState::Running)]));
    assert!(state.apply_jobs(vec![job(1, JobState::Done)]));
    assert_eq!(state.jobs, vec![job(1, JobState::Done)]);
    state.apply_compact(job(1, JobState::Running));
    assert_eq!(state.jobs, vec![job(1, JobState::Running)]);
}

struct Away;

impl ryn_api::PartialBackend for Away {
    fn libraries(&self) -> ryn_api::ApiResult<Vec<LibraryInfo>> {
        Ok(Vec::new())
    }

    fn jobs(&self) -> ryn_api::ApiResult<Vec<Job>> {
        Err(ryn_api::ApiError::new(
            ryn_api::ErrorKind::Network,
            "Can't reach the Mac.",
        ))
    }
}

#[test]
fn a_compaction_stays_known_while_the_other_device_is_away() {
    use crate::settings::actions;
    let running = vec![job(1, JobState::Running)];
    let mut state = SettingsState {
        jobs: running.clone(),
        ..SettingsState::default()
    };
    assert_eq!(actions::load_jobs(&Away), Ok(None));
    state.apply_libraries(actions::load_libraries(&Away).unwrap());
    assert_eq!(state.jobs, running);
    assert!(state.apply_jobs(vec![job(1, JobState::Done)]));
}

#[test]
fn the_devices_give_a_new_port_once() {
    let mut state = SettingsState::default();
    let mut port_after = |port| {
        let reply = DevicesReply {
            status: Some(ServerStatus {
                port,
                ..ServerStatus::default()
            }),
            ..paired_devices(&[])
        };
        state.apply_devices(reply).port
    };
    assert_eq!(port_after(7313), Some(7313));
    assert_eq!(port_after(7313), None);
    assert_eq!(port_after(7400), Some(7400));
}

fn code_made_at(made: i64) -> PairingCode {
    PairingCode {
        code: "123456".into(),
        level: Level::Reading,
        expires: Timestamp(made + ryn_api::server::CODE_LIFETIME_MS),
        name: "This Mac".into(),
        addresses: Vec::new(),
    }
}

fn paired_devices(devices: &[(&str, i64)]) -> DevicesReply {
    DevicesReply {
        status: None,
        macs: ConnectedMacs {
            macs: devices
                .iter()
                .map(|(name, paired_at)| PairedMac {
                    paired_at: Timestamp(*paired_at),
                    ..mac(name, name)
                })
                .collect(),
            ..ConnectedMacs::default()
        },
        connection: Ok(Connection::this_mac("This Mac")),
        this_mac: None,
        offline: None,
        pending: None,
    }
}

#[test]
fn the_sheet_names_only_a_device_that_pairs_after_its_code() {
    for listed_before in [false, true] {
        let mut state = SettingsState::default();
        if listed_before {
            state.apply_devices(paired_devices(&[("iPad", 4_999)]));
        }
        state.begin_pairing(Level::Reading);
        state.apply_pairing_code(code_made_at(5_000));
        let mut named = |devices: &[(&str, i64)]| {
            state.apply_devices(paired_devices(devices));
            state.newly_paired.clone()
        };
        assert_eq!(named(&[("iPad", 4_999)]), None);
        let phone = named(&[("iPad", 4_999), ("Phone", 5_000)]);
        assert_eq!(phone.as_deref(), Some("Phone"));
        let again = named(&[("iPad", 7_000), ("Phone", 5_000)]);
        assert_eq!(again.as_deref(), Some("iPad"), "it paired again");
        let listed: Vec<&str> = state.macs.macs.iter().map(|m| m.name.as_str()).collect();
        assert_eq!(listed, ["iPad", "Phone"]);
    }
}

#[test]
fn another_code_of_the_sheet_waits_for_the_next_device() {
    let mut state = SettingsState::default();
    state.begin_pairing(Level::Reading);
    state.apply_pairing_code(code_made_at(5_000));
    state.begin_pairing(Level::Admin);
    state.apply_pairing_code(code_made_at(7_000));
    state.apply_devices(paired_devices(&[("iPad", 6_000)]));
    assert_eq!(
        state.newly_paired.as_deref(),
        Some("iPad"),
        "it paired with the first code"
    );
    state.begin_pairing(Level::Reading);
    state.apply_pairing_code(code_made_at(8_000));
    state.apply_devices(paired_devices(&[("iPad", 6_000)]));
    assert_eq!(state.newly_paired, None, "the sheet already named it");
    state.apply_devices(paired_devices(&[("iPad", 6_000), ("Phone", 9_000)]));
    assert_eq!(state.newly_paired.as_deref(), Some("Phone"));
}

fn downloading() -> DictionaryState {
    DictionaryState::Downloading {
        done: 1,
        total: Some(2),
        seconds_left: None,
    }
}

#[test]
fn a_tick_loads_what_changes_on_its_own() {
    let three = |state: &mut SettingsState, tab| [(); 3].map(|()| state.tick(tab));
    let nothing = [TickLoad::Nothing; 3];

    let mut state = SettingsState::default();
    assert_eq!(three(&mut state, Tab::Libraries), nothing);
    state = SettingsState {
        jobs: vec![job(1, JobState::Running)],
        ..SettingsState::default()
    };
    assert_eq!(three(&mut state, Tab::Libraries), [TickLoad::Jobs; 3]);

    state = SettingsState::default();
    assert_eq!(three(&mut state, Tab::Devices), nothing);
    assert_eq!(state.tick(Tab::Devices), TickLoad::Devices);
    state = SettingsState {
        pairing: Some(code_made_at(5_000)),
        ..SettingsState::default()
    };
    assert_eq!(three(&mut state, Tab::Devices), [TickLoad::Devices; 3]);

    state = SettingsState::default();
    state.languages.fonts = vec![ryn_api::ScriptFont {
        script: ryn_api::Script::Tamil,
        size: 9_400_000,
        ready: false,
        download: DictionaryState::NotDownloaded,
        used: None,
        families: Vec::new(),
        serif_families: Vec::new(),
    }];
    assert_eq!(three(&mut state, Tab::Language), nothing);
    state.languages.fonts[0].download = downloading();
    assert_eq!(three(&mut state, Tab::Language), [TickLoad::Language; 3]);
}

#[test]
fn the_tab_reading_follows_the_downloads_of_dictionaries_and_voices_in_turn() {
    use TickLoad::{Dictionaries, Nothing, Speak};
    let dictionary = DictionaryInfo {
        name: "WordNet".into(),
        state: downloading(),
        downloadable: true,
        download_size: None,
        disk_size: None,
        kept: 0,
        installed_at: None,
        language: None,
        attribution: None,
    };
    let voices = ryn_api::listen::VoicePack {
        id: "natural".into(),
        quality: ryn_api::listen::VoiceQuality::Natural,
        languages: vec!["en".into()],
        size: 1,
        state: downloading(),
        kept: 0,
    };
    for (dictionaries, packs, loads) in [
        (vec![], vec![], [Nothing; 4]),
        (vec![dictionary.clone()], vec![], [Dictionaries; 4]),
        (vec![], vec![voices.clone()], [Speak; 4]),
        (
            vec![dictionary],
            vec![voices],
            [Speak, Dictionaries, Speak, Dictionaries],
        ),
    ] {
        let mut state = SettingsState {
            dictionaries,
            ..SettingsState::default()
        };
        state.speak.packs = packs;
        assert_eq!([(); 4].map(|()| state.tick(Tab::Reading)), loads);
    }
}

#[test]
fn each_fourth_tick_checks_the_list_of_the_libraries_that_the_tab_shows() {
    let four = |state: &mut SettingsState, tab| [(); 4].map(|()| state.tick(tab));
    for tab in [Tab::Libraries, Tab::Library3d] {
        let mut state = SettingsState::default();
        let nothing = TickLoad::Nothing;
        assert_eq!(
            four(&mut state, tab),
            [nothing, nothing, nothing, TickLoad::LibrariesVersion]
        );
        state.connection.state = LinkState::Unreachable;
        assert_eq!(four(&mut state, tab), [nothing; 4]);
    }

    let state = SettingsState {
        libraries_version: Some(1),
        ..SettingsState::default()
    };
    assert!(!state.libraries_changed(Some(1)));
    assert!(!state.libraries_changed(None), "no answer");
    assert!(state.libraries_changed(Some(2)));
}

#[test]
fn the_same_look_speed_changes_nothing() {
    let state = SettingsState::default();
    let shown = state.library3d.look_speed;
    assert_eq!(state.look_speed_settings(shown, false), None);
    assert!(state.look_speed_settings(shown, true).is_some());
    let faster = state.look_speed_settings(shown + 0.5, false);
    assert_eq!(
        faster.map(|s| s.look_speed),
        Some(state.library3d.look_speed + 0.5)
    );
}

#[test]
fn each_tab_loads_its_lists_in_order() {
    assert!(Tab::Appearance.loads().is_empty());
    assert_eq!(Tab::Language.loads(), &[TabLoad::Language]);
    assert_eq!(Tab::Reading.loads(), &[TabLoad::Reading]);
    assert_eq!(Tab::Accessibility.loads(), &[TabLoad::Reading]);
    assert_eq!(Tab::Libraries.loads(), &[TabLoad::Libraries]);
    assert_eq!(
        Tab::Library3d.loads(),
        &[TabLoad::Libraries, TabLoad::Library3d]
    );
    assert_eq!(Tab::Ereaders.loads(), &[TabLoad::Ereaders]);
    assert_eq!(Tab::Services.loads(), &[TabLoad::Services]);
    assert_eq!(Tab::Devices.loads(), &[TabLoad::Devices]);
}

#[test]
fn a_changed_list_loads_again_only_on_its_tab() {
    assert!(Tab::Libraries.reloads(TabLoad::Libraries));
    assert!(!Tab::Devices.reloads(TabLoad::Libraries));
    assert!(Tab::Ereaders.reloads(TabLoad::Ereaders));
    assert!(!Tab::Libraries.reloads(TabLoad::Ereaders));
    assert!(Tab::Devices.reloads(TabLoad::Devices));
    assert!(!Tab::Reading.reloads(TabLoad::Devices));
    assert!(!Tab::Reading.reloads(TabLoad::Reading));
    assert!(!Tab::Library3d.reloads(TabLoad::Library3d));
    assert!(Tab::Library3d.reloads(TabLoad::Libraries));
    assert!(Tab::Services.reloads(TabLoad::Services));
    assert!(!Tab::Libraries.reloads(TabLoad::Services));
    assert!(!Tab::Services.reloads(TabLoad::Libraries));
}

#[test]
fn another_tab_closes_the_edit_and_the_messages() {
    let mut state = SettingsState {
        editing: Some(Editing::NewLibrary),
        message: Some("Failed".into()),
        ..Default::default()
    };
    state.set_load_error(
        "ereaders",
        Some(ryn_api::ApiError::other("The disk is full.")),
    );
    assert_eq!(state.show_tab(Tab::Reading, Tab::Reading), None);
    assert_eq!(state.editing, Some(Editing::NewLibrary));
    assert_eq!(state.message.as_deref(), Some("Failed"));
    assert_eq!(
        state.show_tab(Tab::Reading, Tab::Libraries),
        Some(Tab::Libraries)
    );
    assert_eq!(state.editing, None);
    assert_eq!(state.error(), None);
}

#[test]
fn a_hidden_tab_shows_other_devices() {
    let mut state = SettingsState::default();
    assert_eq!(state.shown_tab(Tab::Libraries), Tab::Libraries);
    state.connection = another("192.168.1.20:7313");
    assert_eq!(state.shown_tab(Tab::Libraries), Tab::Devices);
    assert_eq!(state.shown_tab(Tab::Reading), Tab::Reading);
    assert_eq!(state.show_tab(Tab::Devices, Tab::Libraries), None);
    assert_eq!(
        state.show_tab(Tab::Reading, Tab::Libraries),
        Some(Tab::Devices)
    );
}

#[test]
fn your_e_readers_names_a_connected_device_that_has_not_synced() {
    let mut state = SettingsState::default();
    assert_eq!(
        state.no_ereader_line(),
        "No e-reader has synced yet. Connect a Kobo or a Kindle with a USB cable to sync it."
    );
    let asked = state.ereaders_request();
    state.apply_ereaders(
        &asked,
        EreadersReply {
            ereaders: Ok(Vec::new()),
            connected: vec![ryn_api::DeviceInfo {
                name: "KOBOeReader".into(),
                model: Some("Kobo Libra Colour".into()),
                ..Default::default()
            }],
            backups: Ok(Vec::new()),
        },
    );
    assert_eq!(
        state.no_ereader_line(),
        "Kobo Libra Colour is connected. It shows here after its first sync or send."
    );
}

#[test]
fn a_list_of_settings_that_does_not_load_says_so_before_the_reason() {
    fn full<T>() -> ryn_api::ApiResult<T> {
        Err(ApiError::other("The disk is full."))
    }
    let of_ereaders = |ereaders, backups| {
        let mut state = SettingsState::default();
        let reply = EreadersReply {
            ereaders,
            connected: Vec::new(),
            backups,
        };
        let asked = state.ereaders_request();
        state.apply_ereaders(&asked, reply);
        state.error().map(str::to_owned)
    };
    let mut connection = SettingsState::default();
    connection.apply_devices(DevicesReply {
        connection: full(),
        ..paired_devices(&[])
    });
    let said = Some("The settings did not load. The disk is full.".to_owned());
    assert_eq!(connection.error().map(str::to_owned), said);
    assert_eq!(of_ereaders(full(), Ok(Vec::new())), said);
    assert_eq!(of_ereaders(Ok(Vec::new()), full()), said);
}
