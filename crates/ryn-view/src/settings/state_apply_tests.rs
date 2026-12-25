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
fn a_hidden_tab_gives_way_to_other_devices() {
    let mut state = SettingsState::default();
    assert_eq!(state.shown_tab(Tab::Libraries), Tab::Libraries);
    state.connection = another("192.168.1.20:7313");
    assert_eq!(state.shown_tab(Tab::Libraries), Tab::Devices);
    assert_eq!(state.shown_tab(Tab::Reading), Tab::Reading);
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
fn a_confirmed_alert_says_what_it_does() {
    let mut state = SettingsState {
        confirm: Some(Confirm::ForgetEreader {
            key: "kobo".into(),
            name: "Kobo".into(),
        }),
        ..SettingsState::default()
    };
    assert_eq!(
        state.begin_confirmed(),
        Some(ConfirmRun::Call(ConfirmCall::ForgetEreader("kobo".into())))
    );
    assert_eq!(state.confirm, None);
    assert_eq!(state.begin_confirmed(), None);
    state.confirm = Some(Confirm::Disconnect {
        name: "Sid’s iMac".into(),
    });
    assert_eq!(state.begin_confirmed(), Some(ConfirmRun::Disconnect));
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
fn the_devices_give_the_new_port_once_and_the_new_pairing() {
    let mut state = SettingsState {
        pairing: Some(PairingCode {
            code: "123456".into(),
            level: Level::Reading,
            expires: Timestamp(0),
            name: "This Mac".into(),
            addresses: Vec::new(),
        }),
        pairing_since: Some(Timestamp(1)),
        ..SettingsState::default()
    };
    let reply = |port| DevicesReply {
        status: Some(ServerStatus {
            port,
            ..ServerStatus::default()
        }),
        macs: ConnectedMacs {
            macs: vec![
                mac("a", "Old"),
                PairedMac {
                    paired_at: Timestamp(1),
                    ..mac("b", "New")
                },
            ],
            ..ConnectedMacs::default()
        },
        connection: Ok(Connection::this_mac("This Mac")),
        this_mac: None,
        offline: None,
        pending: None,
    };
    let applied = state.apply_devices(reply(7313));
    assert_eq!(applied.port, Some(7313));
    assert_eq!(state.newly_paired.as_deref(), Some("New"));
    assert_eq!(state.apply_devices(reply(7313)).port, None);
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
fn a_pairing_before_the_first_load_names_only_a_device_that_pairs_after_its_code() {
    let mut state = SettingsState::default();
    state.begin_pairing(Level::Reading);
    state.apply_pairing_code(code_made_at(5_000));
    state.apply_devices(paired_devices(&[("iPad", 4_999)]));
    assert_eq!(state.newly_paired, None);
    state.apply_devices(paired_devices(&[("iPad", 4_999), ("Phone", 6_000)]));
    assert_eq!(state.newly_paired.as_deref(), Some("Phone"));
}

#[test]
fn a_listed_device_that_pairs_again_is_newly_paired() {
    let mut state = SettingsState::default();
    state.apply_devices(paired_devices(&[("iPad", 1_000)]));
    state.begin_pairing(Level::Reading);
    state.apply_pairing_code(code_made_at(5_000));
    state.apply_devices(paired_devices(&[("iPad", 1_000)]));
    assert_eq!(state.newly_paired, None);
    state.apply_devices(paired_devices(&[("iPad", 6_000)]));
    assert_eq!(state.newly_paired.as_deref(), Some("iPad"));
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

#[test]
fn a_tick_loads_what_changes_on_its_own() {
    let mut state = SettingsState::default();
    assert_eq!(state.tick(Tab::Libraries), TickLoad::Nothing);
    state.jobs = vec![job(1, JobState::Running)];
    assert_eq!(state.tick(Tab::Libraries), TickLoad::Jobs);
    assert_eq!(state.tick(Tab::Devices), TickLoad::Nothing);
    assert_eq!(state.tick(Tab::Devices), TickLoad::Devices);
    assert_eq!(state.ticks, 4);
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
    assert_eq!(state.look_speed_settings(state.library3d.look_speed), None);
    let faster = state.look_speed_settings(state.library3d.look_speed + 0.5);
    assert_eq!(
        faster.map(|s| s.look_speed),
        Some(state.library3d.look_speed + 0.5)
    );
}

#[test]
fn each_tab_loads_its_lists_in_order() {
    assert!(Tab::Appearance.loads().is_empty());
    assert_eq!(Tab::Reading.loads(), &[TabLoad::Reading]);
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
fn another_tab_closes_the_edit_and_the_message() {
    let mut state = SettingsState {
        editing: Some(Editing::NewLibrary),
        message: Some("Failed".into()),
        ..Default::default()
    };
    assert_eq!(state.show_tab(Tab::Reading, Tab::Reading), None);
    assert_eq!(state.editing, Some(Editing::NewLibrary));
    assert_eq!(state.message.as_deref(), Some("Failed"));
    assert_eq!(
        state.show_tab(Tab::Reading, Tab::Libraries),
        Some(Tab::Libraries)
    );
    assert_eq!(state.editing, None);
    assert_eq!(state.message, None);
}

#[test]
fn a_hidden_tab_shows_other_devices() {
    let mut state = SettingsState {
        connection: another("192.168.1.20:7313"),
        ..Default::default()
    };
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
fn the_services_load_without_the_libraries() {
    let mut state = SettingsState::default();
    let goodreads = ServiceInfo {
        id: "goodreads".into(),
        name: "Goodreads".into(),
        connected: false,
        unreadable: false,
        last_synced: None,
        developer_key: ryn_api::DeveloperKeyState::Configured,
    };
    state.apply_services(vec![goodreads.clone()]);
    assert_eq!(state.services, vec![goodreads]);
    assert!(state.libraries.is_empty());
    assert_eq!(state.tick(Tab::Services), TickLoad::Nothing);
}
