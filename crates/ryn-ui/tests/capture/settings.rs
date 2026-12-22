//! The Settings window of the capture screens: its sample data and its tabs.

use super::*;

fn sample_date(date: &str) -> Timestamp {
    Timestamp::parse_rfc3339(&format!("{date}T12:00:00Z")).unwrap()
}

/// The libraries of `SettingsLibraries`.
pub(crate) fn settings_libraries() -> Vec<LibraryInfo> {
    [
        ("home", "Home library"),
        ("fiction", "Fiction archive"),
        ("kids", "Kids"),
    ]
    .into_iter()
    .map(|(id, name)| LibraryInfo {
        id: LibraryId(id.into()),
        name: name.into(),
        data_folder: PathBuf::from(format!("/Users/admin/Libraries/{name}")),
    })
    .collect()
}

/// The figures of the libraries of `SettingsLibraries`.
pub(crate) fn settings_stats(library: &LibraryId) -> LibraryStats {
    match library.0.as_str() {
        "fiction" => LibraryStats {
            books: 1206,
            size_bytes: 41_000_000_000,
            reclaimable_bytes: 2_100_000_000,
            removed_books: 40,
            compacted_at: Some(sample_date("2026-06-30")),
            volume: Some("Shelf".into()),
            had_books: true,
        },
        "kids" => LibraryStats {
            books: 58,
            size_bytes: 1_200_000_000,
            compacted_at: Some(sample_date("2026-08-14")),
            had_books: true,
            ..LibraryStats::default()
        },
        _ => LibraryStats {
            books: 412,
            size_bytes: 18_400_000_000,
            reclaimable_bytes: 140_000_000,
            removed_books: 3,
            compacted_at: Some(sample_date("2026-09-02")),
            volume: None,
            had_books: true,
        },
    }
}

/// The e-readers of `SettingsDevices`.
pub(crate) fn settings_ereaders() -> Vec<KnownDevice> {
    vec![
        KnownDevice {
            key: "kobo:clara".into(),
            name: "Kobo Clara 2E".into(),
            custom_name: None,
            model: Some("Kobo Clara 2E".into()),
            volume: "KOBOeReader".into(),
            art: None,
            first_synced: sample_date("2024-03-14"),
            last_synced: Some(sample_date("2026-10-16")),
            // The books synced: the Kobo holds 34, 3 of them not in the library
            // (`SettingsDevices.dc.html`).
            books: 31,
            connected: Some(PathBuf::from("/Volumes/KOBOeReader")),
        },
        KnownDevice {
            key: "kobo:libra".into(),
            name: "Kobo Libra 2".into(),
            custom_name: None,
            model: Some("Kobo Libra 2".into()),
            volume: "KOBOeReader".into(),
            art: None,
            first_synced: sample_date("2025-01-20"),
            last_synced: Some(sample_date("2026-08-02")),
            books: 12,
            connected: None,
        },
    ]
}

/// The screens of the backups under Settings › E-readers › Backups:
/// settings-ereaders-backups (`SettingsDevicesBackups`), settings-ereaders-restore
/// (`SettingsDevicesRestore`), settings-ereaders-restore-no-library
/// (`SettingsDevicesRestoreNoLibrary`), and settings-ereaders-restored
/// (`SettingsDevicesRestored`).
pub(crate) fn backups_screen(screen: &str) -> bool {
    matches!(
        screen,
        "settings-ereaders-backups"
            | "settings-ereaders-restore"
            | "settings-ereaders-restore-no-library"
            | "settings-ereaders-restored"
    )
}

/// The ID of the connected Kobo Clara 2E of the capture screens, and the device of its
/// backups.
const CLARA_ID: &str = "6f1d2c3a";

/// The e-readers of `SettingsDevicesBackups`: the connected Kobo Clara 2E, and a Kindle 4
/// that is not connected.
pub(crate) fn backups_ereaders() -> Vec<KnownDevice> {
    let clara = KnownDevice {
        key: format!("kobo:{CLARA_ID}"),
        ..settings_ereaders().remove(0)
    };
    let kindle = KnownDevice {
        key: "kindle:9f8e7d6c".into(),
        name: "Kindle 4".into(),
        custom_name: None,
        model: Some("Kindle 4".into()),
        volume: "Kindle".into(),
        art: None,
        first_synced: sample_date("2025-06-01"),
        last_synced: Some(sample_date("2026-12-02")),
        books: 8,
        connected: None,
    };
    vec![clara, kindle]
}

/// The name of a backup at `at`, as `docs/storage.md` gives it ("kobo-backups/").
fn backup_name(at: Timestamp, suffix: &str) -> (String, String) {
    let time = Timestamp(at.0 / 1000 * 1000).to_rfc3339().replace(':', "-");
    (format!("{time}{suffix}"), time)
}

/// The backups of `SettingsDevicesBackups`: seven of the Kobo Clara 2E, the newest of today
/// and of yesterday, and one of the Kindle 4. After the restore of
/// `SettingsDevicesRestored`, a new backup of a minute ago holds the database that the
/// restore replaced.
pub(crate) fn sample_backups(restored: bool) -> Vec<DeviceBackup> {
    const MINUTE: i64 = 60_000;
    let now = Timestamp::now().0;
    let mut clara: Vec<Timestamp> = Vec::new();
    if restored {
        clara.push(Timestamp(now - MINUTE));
    }
    clara.extend([
        Timestamp(now - 31 * MINUTE),
        Timestamp(now - 24 * 60 * MINUTE),
    ]);
    clara.extend(
        [
            "2026-12-03T20:19:47Z",
            "2026-11-28T18:05:12Z",
            "2026-11-20T08:44:30Z",
            "2026-11-02T19:10:03Z",
            "2026-10-16T21:31:55Z",
        ]
        .map(|time| Timestamp::parse_rfc3339(time).unwrap()),
    );
    let mut backups: Vec<DeviceBackup> = clara
        .into_iter()
        .map(|at| {
            let (name, time) = backup_name(at, &format!(".{CLARA_ID}"));
            DeviceBackup {
                name,
                kind: DeviceKind::Kobo,
                device: Some(CLARA_ID.into()),
                time,
                files: vec![".kobo/KoboReader.sqlite".into()],
            }
        })
        .collect();
    let (name, time) = backup_name(
        Timestamp::parse_rfc3339("2026-12-02T09:12:00Z").unwrap(),
        "-kindle.9f8e7d6c",
    );
    backups.push(DeviceBackup {
        name,
        kind: DeviceKind::Kindle,
        device: Some("9f8e7d6c".into()),
        time,
        files: vec![
            "documents/Emma - Jane Austen.mbp".into(),
            "system/collections.json".into(),
        ],
    });
    backups
}

/// The lookup screens without a ready dictionary: `LinuxReaderLookup` (no download yet)
/// and the states of `LinuxLookupDownload`.
pub(crate) fn no_dictionary_screen(screen: &str) -> bool {
    matches!(
        screen,
        "lookup-no-dictionary"
            | "lookup-downloading"
            | "lookup-getting-ready"
            | "lookup-download-error"
            | "lookup-trying-again"
    )
}

/// The dictionaries of `SettingsReading` and the states of `SettingsWordNet`.
pub(crate) fn settings_dictionaries(screen: &str) -> Vec<DictionaryInfo> {
    let (state, kept, installed) = match screen {
        "settings-wordnet" => (
            DictionaryState::Downloading {
                done: 7_900_000,
                total: Some(11_400_000),
                seconds_left: Some(60),
            },
            0,
            None,
        ),
        // The entries of My Words come from a dictionary that is ready, so that a term
        // without an entry has none in it ("vellichor" of `NotebookWords.dc.html`).
        "settings-wordnet-ready" | "notebook-words" | "notebook-words-long" => {
            (DictionaryState::Ready, 0, Some(sample_date("2026-12-14")))
        }
        // The lookup popover while Open English WordNet downloads (`LinuxLookupDownload.dc.html`).
        "lookup-downloading" => (
            DictionaryState::Downloading {
                done: 7_900_000,
                total: Some(11_400_000),
                seconds_left: Some(60),
            },
            0,
            None,
        ),
        "lookup-getting-ready" => (
            DictionaryState::Finishing {
                done: 5_700_000,
                total: 11_400_000,
            },
            0,
            None,
        ),
        "lookup-download-error" => (
            DictionaryState::Failed {
                message: ryn_text::text!(
                    "core-download-stopped",
                    reason = ryn_text::text!("core-download-lost")
                ),
            },
            7_900_000,
            None,
        ),
        "settings-wordnet-error" => (
            DictionaryState::Failed {
                message: ryn_text::text!(
                    "core-download-stopped",
                    reason = ryn_text::text!("core-download-lost")
                ),
            },
            7_900_000,
            None,
        ),
        // The try has no answer of a server yet.
        "lookup-trying-again" | "settings-wordnet-trying-again" => (
            DictionaryState::Downloading {
                done: 7_900_000,
                total: None,
                seconds_left: None,
            },
            7_900_000,
            None,
        ),
        _ => (DictionaryState::NotDownloaded, 0, None),
    };
    // Only macOS has a system dictionary (`docs/reading/dictionaries.md`), as the backend says there.
    let system = ryn_api::system::MAC.then(|| DictionaryInfo {
        name: "macOS Dictionary".into(),
        state: DictionaryState::Ready,
        downloadable: false,
        download_size: None,
        disk_size: None,
        kept: 0,
        installed_at: None,
        language: None,
        attribution: None,
    });
    system
        .into_iter()
        .chain([DictionaryInfo {
            name: "Open English WordNet".into(),
            state,
            downloadable: true,
            download_size: Some(11_400_000),
            disk_size: Some(22_900_000),
            kept,
            installed_at: installed,
            language: Some(ryn_text::text!("dict-wordnet-language").into()),
            attribution: Some(Attribution {
                text: "Definitions from Open English WordNet, by the Open English WordNet team, under CC BY 4.0. Based on Princeton WordNet. Readwyn changes the form of the entries."
                    .into(),
                licence: "CC BY 4.0".into(),
                licence_url: "https://creativecommons.org/licenses/by/4.0/".into(),
                source_url: "https://en-word.net/".into(),
                notice: Some(Notice {
                    name: "WordNet License".into(),
                    path: "/tmp/WNDB_License.txt".into(),
                }),
            }),
        }])
        .collect()
}

/// The screens of Settings › Other devices › Reader apps: reader-apps
/// (`SettingsReaderApps`), reader-apps-off, reader-apps-this-mac, reader-apps-server-off,
/// reader-app-add (`OpdsAdd`), reader-app-added (`OpdsAdded`), and
/// alert-remove-reader-app (`OpdsRemove`). The tab shows its end.
fn reader_apps_screen(screen: &str) -> bool {
    screen.starts_with("reader-app") || screen == "alert-remove-reader-app"
}

pub(crate) fn settings_reader_apps(screen: &str) -> ReaderApps {
    let now = Timestamp::now();
    let day = 86_400_000;
    let app = |id: &str, name: &str, user: &str, last: Option<i64>, reading| ReaderApp {
        id: id.into(),
        name: name.into(),
        user: user.into(),
        added_at: Timestamp(now.0 - 30 * day),
        last_connected: last.map(|ago| Timestamp(now.0 - ago)),
        currently_reading: reading,
    };
    let this_mac = screen == "reader-apps-this-mac";
    // A settings file that does not parse keeps the server off (`SettingsMacsDamaged`).
    let server_off = matches!(
        screen,
        "reader-apps-server-off"
            | "settings-devices-off"
            | "settings-devices-damaged"
            | "settings-devices-reset"
    );
    let sharing = screen != "reader-apps-off";
    let listening = sharing && !server_off;
    ReaderApps {
        sharing,
        server_enabled: !server_off,
        listen: if this_mac {
            ListenAddress::ThisMac
        } else {
            ListenAddress::Network("192.168.1.20".into())
        },
        port: 7314,
        addresses: match (listening, this_mac) {
            (false, _) => Vec::new(),
            (true, true) => vec!["http://127.0.0.1:7314/opds".into()],
            (true, false) => vec!["http://192.168.1.20:7314/opds".into()],
        },
        names: if this_mac {
            Vec::new()
        } else {
            vec!["mac.home".into()]
        },
        listen_error: None,
        apps: if this_mac {
            Vec::new()
        } else {
            vec![
                app(
                    "kindle",
                    "Kindle Scribe KOReader",
                    "kindle-scribe-koreader",
                    Some(3_600_000),
                    true,
                ),
                app(
                    "ipad",
                    "Sid’s iPad · Panels",
                    "sid-s-ipad-panels",
                    Some(day),
                    false,
                ),
                app("boox", "Boox Note Air", "boox-note-air", None, false),
            ]
        },
    }
}

/// The server of `SettingsMacs` (on, on the Wi-Fi) and `SettingsMacsOff`, and of the
/// reader-apps screens.
pub(crate) fn settings_server(screen: &str) -> Option<ServerStatus> {
    if screen == "settings-devices-end" {
        return settings_server("settings-devices");
    }
    // `SettingsMacsPaused`: the Mac is on a network that the user did not share on.
    if screen == "settings-devices-paused" {
        let mut status = settings_server("settings-devices")?;
        status.network_paused = true;
        status.addresses.clear();
        status.connected_macs = 0;
        status.requests = 0;
        return Some(status);
    }
    // `SettingsMacsDamaged` and its alert `SettingsMacsResetSettings`: server.json does not
    // parse, so the server runs with the default settings (off).
    if matches!(
        screen,
        "settings-devices-damaged" | "settings-devices-reset"
    ) {
        let mut status = settings_server("settings-devices-off")?;
        status.listen_error = Some(ryn_text::text!("core-file-unreadable", what = "server"));
        status.damaged = Some(DamagedFile::ServerSettings);
        return Some(status);
    }
    // `SettingsMacsKeyDamaged` and its alert `SettingsMacsResetKey`: the stored key does not
    // parse, so no device connects.
    if matches!(
        screen,
        "settings-devices-key-damaged" | "settings-devices-reset-key"
    ) {
        let mut status = settings_server("settings-devices")?;
        status.listen_error = Some(ryn_text::text!("server-key-unreadable").to_owned());
        status.damaged = Some(DamagedFile::ServerKey);
        status.connected_macs = 0;
        status.requests = 0;
        return Some(status);
    }
    // `SettingsMacsInApp`: Readwyn server is on, but it runs in the app only.
    if screen == "settings-devices-in-app" {
        let mut status = settings_server("settings-devices")?;
        status.background = false;
        return Some(status);
    }
    if reader_apps_screen(screen) {
        let mut status = match screen {
            "reader-apps-server-off" => settings_server("settings-devices-off"),
            _ => settings_server("settings-devices"),
        }?;
        // The boards of the reader apps show no request in the state line.
        status.requests = 0;
        if screen == "reader-apps-this-mac" {
            status.listen = ListenAddress::ThisMac;
            status.addresses.clear();
        }
        return Some(status);
    }
    let on = matches!(
        screen,
        "settings-devices" | "pair-code" | "pair-code-locked" | "alert-remove-device"
    );
    if !on && screen != "settings-devices-off" {
        return None;
    }
    Some(ServerStatus {
        enabled: on,
        running: true,
        // `LinuxSettingsMacs.dc.html` names the computer by its host name.
        name: if !ryn_api::system::MAC && screen == "settings-devices" {
            "sid-desktop"
        } else {
            "Sid’s iMac"
        }
        .into(),
        listen: if on {
            ListenAddress::Network("192.168.1.20".into())
        } else {
            ListenAddress::ThisMac
        },
        port: 7313,
        addresses: if on {
            vec!["192.168.1.20:7313".into()]
        } else {
            Vec::new()
        },
        networks: vec![Network {
            name: "Wi-Fi".into(),
            ip: "192.168.1.20".into(),
        }],
        connected_macs: if on { 2 } else { 0 },
        menu_bar_icon: true,
        // `SettingsMacs` shows a request that waits: the state line counts it.
        requests: u32::from(screen == "settings-devices"),
        listen_error: None,
        show: None,
        access_requests: 0,
        background: true,
        command_host: None,
        network_paused: false,
        damaged: None,
    })
}

/// The paired devices of `SettingsMacs` and `SettingsMacsOff`, and of the reader-apps
/// screens.
pub(crate) fn settings_macs(screen: &str) -> Option<ConnectedMacs> {
    if matches!(
        screen,
        "settings-devices-damaged" | "settings-devices-reset"
    ) {
        return settings_macs("settings-devices-off");
    }
    if matches!(
        screen,
        "settings-devices-key-damaged" | "settings-devices-reset-key"
    ) {
        let mut macs = settings_macs("settings-devices")?;
        // No device connects with a key that does not parse, and no request waits.
        macs.requests.clear();
        for mac in &mut macs.macs {
            mac.connected = false;
        }
        return Some(macs);
    }
    if matches!(
        screen,
        "settings-devices-end" | "settings-devices-in-app" | "settings-devices-paused"
    ) {
        return settings_macs("settings-devices");
    }
    if reader_apps_screen(screen) {
        return settings_macs(match screen {
            "reader-apps-server-off" => "settings-devices-off",
            _ => "settings-devices",
        });
    }
    let on = matches!(
        screen,
        "settings-devices" | "pair-code" | "pair-code-locked" | "alert-remove-device"
    );
    if !on && screen != "settings-devices-off" {
        return None;
    }
    let now = Timestamp::now();
    let day = 86_400_000;
    let mac = |id: &str, name: &str, level, connected, last: i64| PairedMac {
        id: id.into(),
        name: name.into(),
        level,
        connected,
        last_connected: Some(Timestamp(now.0 - last)),
        paired_at: Timestamp(now.0 - 60 * day),
    };
    Some(if on {
        ConnectedMacs {
            requests: vec![PairRequest {
                id: "macbook-air".into(),
                name: "Sid’s MacBook Air".into(),
                address: "192.168.1.31".into(),
                number: "731054".into(),
                at: now,
            }],
            macs: vec![
                mac("studio", "Studio Mac mini", Level::Admin, true, 0),
                mac("living", "Living room iMac", Level::Guest, true, 0),
                mac("old", "Old MacBook Pro", Level::Reading, false, 21 * day),
            ],
            access_requests: Vec::new(),
            // `PairCodeLocked`: too many wrong codes closed the code.
            codes_closed: screen == "pair-code-locked",
        }
    } else {
        ConnectedMacs {
            requests: Vec::new(),
            macs: vec![
                mac("studio", "Studio Mac mini", Level::Admin, false, 3_600_000),
                mac("living", "Living room iMac", Level::Guest, false, day),
            ],
            access_requests: Vec::new(),
            codes_closed: false,
        }
    })
}

/// The tab of a screen of the Settings window, if SCREEN is one: settings (Appearance),
/// settings-reading, settings-wordnet (the download), settings-wordnet-ready,
/// settings-wordnet-error, settings-wordnet-trying-again, settings-libraries, settings-libraries-delete
/// (`SettingsLibrariesDelete`), settings-3d (`Settings3d`, with the group Space),
/// settings-reading-services (`SettingsReadingServices`), settings-libraries-no-key
/// (`SettingsLibrariesServiceKey`, the tab Reading services), settings-service-key
/// (`SettingsServiceKey`), settings-service-key-refused (`SettingsServiceKeyRefused`),
/// settings-libraries-command-line (`SettingsLibrariesCommandLine`, scrolled to its end),
/// settings-libraries-command-line-store (`SettingsLibrariesCommandLineStore`, scrolled to its
/// end), settings-libraries-command-line-damaged (`SettingsLibrariesCommandLineDamaged`,
/// scrolled to its end), settings-libraries-command-line-reset
/// (`SettingsLibrariesCommandLineReset`), settings-ereaders, the screens of [`backups_screen`],
/// settings-devices
/// (`SettingsMacs`), settings-devices-end (`SettingsMacs` scrolled to its end),
/// settings-devices-in-app (`SettingsMacsInApp`), settings-devices-paused
/// (`SettingsMacsPaused`), settings-devices-off, settings-devices-damaged
/// (`SettingsMacsDamaged`), settings-devices-reset (`SettingsMacsResetSettings`),
/// settings-devices-key-damaged (`SettingsMacsKeyDamaged`), settings-devices-reset-key
/// (`SettingsMacsResetKey`),
/// settings-remote-read, settings-remote-guest, settings-remote-admin, pair-code (the
/// sheet with its level menu open), pair-enter (`PairEnter`),
/// pair-headless (`PairHeadless`), pair-waiting (`PairWaiting`), pair-code-locked
/// (`PairCodeLocked`), pair-wrong-server (`PairWrongServer`), pair-forget-server
/// (`PairForgetServer`), and alert-remove-device (`Alerts`).
pub(crate) fn settings_tab(screen: &str) -> Option<ryn_view::settings::state::Tab> {
    use ryn_view::settings::state::Tab;
    Some(match screen {
        "settings" => Tab::Appearance,
        "settings-speak"
        | "settings-speak-picker"
        | "settings-speak-picker-downloading"
        | "settings-speak-picker-remove" => Tab::Reading,
        "settings-reading"
        | "settings-wordnet"
        | "settings-wordnet-ready"
        | "settings-wordnet-error"
        | "settings-wordnet-trying-again" => Tab::Reading,
        "settings-accessibility" => Tab::Accessibility,
        "settings-libraries" | "settings-libraries-delete" => Tab::Libraries,
        "settings-reading-services"
        | "settings-libraries-no-key"
        | "settings-service-key"
        | "settings-service-key-refused" => Tab::Services,
        "settings-libraries-command-line"
        | "settings-libraries-command-line-store"
        | "settings-libraries-command-line-damaged"
        | "settings-libraries-command-line-reset" => Tab::Libraries,
        "settings-3d" | "settings-3d-downloading" | "settings-3d-none" => Tab::Library3d,
        "settings-language"
        | "settings-language-restart"
        | "settings-language-fonts"
        | "settings-language-remove"
        | "settings-language-downloading" => Tab::Language,
        "settings-ereaders" => Tab::Ereaders,
        screen if backups_screen(screen) => Tab::Ereaders,
        "settings-devices"
        | "settings-devices-end"
        | "settings-devices-in-app"
        | "settings-devices-paused"
        | "settings-devices-off"
        | "settings-devices-damaged"
        | "settings-devices-reset"
        | "settings-devices-key-damaged"
        | "settings-devices-reset-key"
        | "settings-remote-read"
        | "settings-remote-guest"
        | "settings-remote-admin"
        | "pair-code"
        | "pair-enter"
        | "pair-headless"
        | "pair-waiting"
        | "pair-code-locked"
        | "pair-wrong-server"
        | "pair-forget-server"
        | "alert-remove-device" => Tab::Devices,
        screen if reader_apps_screen(screen) => Tab::Devices,
        _ => return None,
    })
}

pub(crate) async fn open_settings(
    cx: &mut AsyncApp,
    screen: &str,
) -> WindowHandle<ryn_ui::settings::SettingsWindow> {
    use ryn_ui::settings::SettingsMenu;
    use ryn_view::settings::state::{Confirm, Tab};
    let tab = settings_tab(screen).expect("a Settings screen");
    let settings = cx
        .update(|cx| ryn_ui::settings::open(Some(tab), cx))
        .unwrap()
        .expect("the Settings window opens");
    let started = Instant::now();
    loop {
        let ready = settings
            .update(cx, |view, _, _| match view.tab {
                Tab::Appearance | Tab::Accessibility => true,
                // The group Space lists the libraries.
                Tab::Library3d => !view.state.libraries.is_empty(),
                Tab::Language => view.state.languages.setting.is_some(),
                Tab::Reading => {
                    !view.state.dictionaries.is_empty()
                        && (!screen.starts_with("settings-speak")
                            || !view.state.speak.languages.is_empty())
                }
                Tab::Libraries => view.state.stats.len() == 3 && !view.state.jobs.is_empty(),
                Tab::Ereaders => !view.state.ereaders.is_empty(),
                Tab::Services => !view.state.services.is_empty(),
                Tab::Devices => {
                    view.state.connection.is_remote()
                        || (view.state.server.is_some()
                            && !view.state.macs.macs.is_empty()
                            && view.opds.state.apps.is_some())
                }
            })
            .unwrap();
        if ready {
            break;
        }
        assert!(
            started.elapsed() < Duration::from_secs(20),
            "timed out waiting for the Settings window"
        );
        cx.background_executor()
            .timer(Duration::from_millis(30))
            .await;
    }
    settings
        .update(cx, |view, window, cx| match screen {
            "settings-speak-picker-downloading" => {
                view.open_speak_picker("en".into(), cx);
            }
            // `SettingsSpeakPicker.dc.html` asks "Remove 64 MB?" in the row of Jenny.
            "settings-speak-picker" | "settings-speak-picker-remove" => {
                let sheet = view.open_speak_picker("en".into(), cx);
                sheet.update(cx, |sheet, cx| sheet.ask_removal("standard-jenny", cx));
            }
            "settings-service-key" | "settings-service-key-refused" => {
                let service = view.state.services[0].clone();
                view.open_service_key(&service, window, cx);
                view.type_service_key(
                    "pY3kR8wLq2ZtVn6Hs0Jd4",
                    "Xb7Qm1Tc9Fw4Ke2Ru8Ya5Lg3Hn6Pd0Sj9Vz1Co4W",
                    cx,
                );
                if screen == "settings-service-key-refused" {
                    view.show_service_key_refused(
                        ryn_text::text!("core-service-key-refused", service = "Goodreads").as_str(),
                        cx,
                    );
                }
            }
            "reader-app-add" => {
                view.open_add_reader_app(window, cx);
                view.type_reader_app_name("Kindle Scribe KOReader", cx);
            }
            "reader-app-added" => view.show_added_reader_app(
                NewReaderApp {
                    app: settings_reader_apps("reader-apps").apps[0].clone(),
                    address: Some("http://192.168.1.20:7314/opds".into()),
                    password: "k7mq-2xfp-9rtw-hb3n".into(),
                },
                cx,
            ),
            "alert-remove-reader-app" => view.ask(
                Confirm::RemoveReaderApp {
                    id: "kindle".into(),
                    name: "Kindle Scribe KOReader".into(),
                },
                cx,
            ),
            "pair-code" => view.open_pairing(Level::Reading, cx),
            "pair-enter" => {
                view.type_address("192.168.1.20:7313", cx);
                view.type_pairing_code("4829", cx);
            }
            "pair-headless" => {
                view.type_address("192.168.1.40:7313", cx);
                view.type_pairing_code("4829", cx);
            }
            "pair-waiting" | "pair-wrong-server" => view.type_address("192.168.1.20:7313", cx),
            "pair-forget-server" => {
                view.type_address("192.168.1.20:7313", cx);
                view.ask(
                    Confirm::ForgetServer {
                        id: SAMPLE_SERVER_ID.into(),
                        name: "Sid’s iMac".into(),
                    },
                    cx,
                );
            }
            "pair-code-locked" => view.open_pairing(Level::Reading, cx),
            "alert-remove-device" => view.ask(
                Confirm::RemoveDevice {
                    id: "living".into(),
                    name: "Living room iMac".into(),
                },
                cx,
            ),
            "settings-devices-reset" => view.ask(
                Confirm::ResetFile {
                    file: DamagedFile::ServerSettings,
                },
                cx,
            ),
            "settings-devices-reset-key" => view.ask(
                Confirm::ResetFile {
                    file: DamagedFile::ServerKey,
                },
                cx,
            ),
            "settings-libraries-command-line-reset" => view.ask(
                Confirm::ResetFile {
                    file: DamagedFile::FolderAccess,
                },
                cx,
            ),
            // `SettingsLibrariesDelete.dc.html`: "Delete…" of Kids, with its books and its size.
            "settings-libraries-delete" => view.ask(
                Confirm::DeleteLibrary {
                    id: LibraryId("kids".into()),
                    name: "Kids".into(),
                    books: 58,
                    size: 1_200_000_000,
                },
                cx,
            ),
            // `SettingsLanguageRemove.dc.html`: the app is in Tamil, and the system has no
            // other font for it.
            "settings-language-remove" => {
                view.state.languages.system_fonts.clear();
                let question = view
                    .state
                    .languages
                    .ask_remove(Script::Tamil, "ta", ryn_api::system::NAME)
                    .expect("the question of the remove");
                view.ask(
                    Confirm::RemoveScriptFont {
                        script: Script::Tamil,
                        title: question.title,
                        message: question.message,
                    },
                    cx,
                );
            }
            // "Restore…" of the backup of 3 Dec, 20:19 on the Kobo Clara 2E: the alert of
            // `SettingsDevicesRestore.dc.html`, without a library in the library window
            // that of `SettingsDevicesRestoreNoLibrary.dc.html`, and after "Restore without
            // syncing" the note of `SettingsDevicesRestored.dc.html`.
            "settings-ereaders-restore"
            | "settings-ereaders-restore-no-library"
            | "settings-ereaders-restored" => {
                if screen == "settings-ereaders-restore-no-library" {
                    ryn_ui::shared::publish(ryn_ui::shared::Change::CurrentLibrary(None), cx);
                }
                let ereaders = view.state.ereaders.clone();
                let connected = view.state.connected_ereaders.clone();
                let (backup, _) = backup_name(
                    Timestamp::parse_rfc3339("2026-12-03T20:19:47Z").unwrap(),
                    &format!(".{CLARA_ID}"),
                );
                assert!(
                    view.state
                        .backups
                        .ask_restore(&backup, &ereaders, &connected),
                    "the backup of 3 Dec restores to the connected Kobo Clara 2E"
                );
                if screen == "settings-ereaders-restored" {
                    let now = Timestamp::now();
                    let offset = ryn_ui::shared::local_offset();
                    let request = view
                        .state
                        .backups
                        .take_restore(None, false, now, offset)
                        .expect("the restore of the alert");
                    let report = RestoreReport {
                        files: vec![".kobo/KoboReader.sqlite".into()],
                        backup: Some(sample_backups(true).remove(0).name),
                        left_out: Vec::new(),
                    };
                    view.state
                        .backups
                        .apply_restore(&request, Ok(report), now, offset);
                }
                cx.notify();
            }
            _ => {}
        })
        .unwrap();
    if reader_apps_screen(screen)
        || backups_screen(screen)
        || matches!(
            screen,
            "settings-devices-end"
                | "settings-speak"
                | "settings-libraries-command-line"
                | "settings-libraries-command-line-store"
                | "settings-libraries-command-line-damaged"
                | "settings-libraries-command-line-reset"
        )
    {
        // The part is at the end of the tab: the tab scrolls to it once it is drawn.
        for _ in 0..10 {
            cx.background_executor()
                .timer(Duration::from_millis(50))
                .await;
            settings
                .update(cx, |view, _, cx| {
                    view.scroll_to_end();
                    cx.notify();
                })
                .unwrap();
        }
    }
    if matches!(
        screen,
        "settings-wordnet"
            | "settings-wordnet-ready"
            | "settings-wordnet-error"
            | "settings-wordnet-trying-again"
    ) {
        if screen == "settings-wordnet-trying-again" {
            // The press on "Try again" of `settings-wordnet-error`.
            settings
                .update(cx, |view, _, cx| {
                    let state = &mut view.state;
                    let now = Timestamp::now();
                    state
                        .retry
                        .start("Open English WordNet", &state.dictionaries, now);
                    cx.notify();
                })
                .unwrap();
        }
        // The row of Open English WordNet shows its state: in a translation the tabs and the preview
        // can put it under the end of the window. English shows it without a scroll. The
        // scroll waits until the window keeps its height: the window takes the height of
        // its tab after the first frames.
        let mut last = None;
        for _ in 0..20 {
            cx.background_executor()
                .timer(Duration::from_millis(50))
                .await;
            let height = settings
                .update(cx, |view, window, cx| {
                    let height = window.viewport_size().height;
                    if last == Some(height) && view.reveal_dictionaries() {
                        cx.notify();
                    }
                    height
                })
                .unwrap();
            last = Some(height);
        }
    }
    if screen == "pair-code" || screen == "pair-code-locked" {
        loop {
            let open = settings
                .update(cx, |view, _, _| view.state.pairing.is_some())
                .unwrap();
            if open {
                break;
            }
            cx.background_executor()
                .timer(Duration::from_millis(30))
                .await;
        }
        if screen == "pair-code-locked" {
            return settings;
        }
        settings
            .update(cx, |view, _, cx| {
                view.toggle_menu(SettingsMenu::PairLevel, cx)
            })
            .unwrap();
    }
    settings
}
