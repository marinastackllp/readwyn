use std::path::PathBuf;

use ryn_api::server::Target;
use ryn_api::{Attribution, LinkState, ListenAddress, Network};

use super::*;

const DAY: i64 = 86_400_000;

fn at(date: &str) -> Timestamp {
    Timestamp::parse_rfc3339(&format!("{date}T12:00:00Z")).unwrap()
}

fn remote(level: Level) -> Connection {
    Connection {
        target: Target::AnotherMac {
            address: "192.168.1.20:7313".into(),
        },
        state: LinkState::Connected,
        name: "Sid’s iMac".into(),
        level: Some(level),
        message: None,
        asked_for: None,
        headless: false,
        pairing_number: None,
        sent_nothing: false,
        refused_pin: None,
        guest_sees: Default::default(),
    }
}

#[test]
fn the_tabs_follow_the_level_on_another_device() {
    let tabs = |connection: &Connection| tabs_with(connection, true);
    assert_eq!(tabs(&Connection::this_mac("Mac")), Tab::ALL.to_vec());
    assert_eq!(tabs(&remote(Level::Admin)), Tab::ALL.to_vec());
    assert_eq!(
        tabs(&remote(Level::Reading)),
        [
            Tab::Appearance,
            Tab::Language,
            Tab::Reading,
            Tab::Accessibility,
            Tab::Library3d,
            Tab::Ereaders,
            Tab::Devices
        ]
    );
    assert_eq!(
        tabs(&remote(Level::Guest)),
        [
            Tab::Appearance,
            Tab::Language,
            Tab::Reading,
            Tab::Accessibility,
            Tab::Library3d,
            Tab::Devices
        ]
    );
    assert!(tabs(&remote(Level::Admin)).contains(&Tab::Services));
    assert!(!tabs(&remote(Level::Reading)).contains(&Tab::Services));
    let mut waiting = remote(Level::Guest);
    waiting.state = LinkState::Waiting;
    waiting.level = None;
    assert_eq!(tabs(&waiting), Tab::ALL.to_vec());
}

#[test]
fn without_the_3d_library_no_tab_names_it() {
    let without = |connection: &Connection| tabs_with(connection, false);
    assert_eq!(
        without(&Connection::this_mac("Mac")),
        [
            Tab::Appearance,
            Tab::Language,
            Tab::Reading,
            Tab::Accessibility,
            Tab::Libraries,
            Tab::Ereaders,
            Tab::Services,
            Tab::Devices
        ]
    );
    assert_eq!(
        without(&remote(Level::Guest)),
        [
            Tab::Appearance,
            Tab::Language,
            Tab::Reading,
            Tab::Accessibility,
            Tab::Devices
        ]
    );
    let here = tabs(&Connection::this_mac("Mac"));
    assert_eq!(
        here.contains(&Tab::Library3d),
        crate::library3d::AVAILABLE,
        "{here:?}"
    );
}

#[test]
fn each_system_names_its_tray_and_only_macos_names_the_dock_and_spoken_content() {
    assert_eq!(tray_section("mac"), "Menu bar");
    assert_eq!(tray_option("mac"), "Show the Readwyn icon in the menu bar");
    assert_eq!(tray_section("linux"), "System tray");
    assert_eq!(
        tray_option("linux"),
        "Show the Readwyn icon in the system tray"
    );
    assert_eq!(tray_section("windows"), "Notification area");
    assert_eq!(
        tray_option("windows"),
        "Show the Readwyn icon in the notification area"
    );
    assert!(tray_hidden("mac").starts_with("The menu bar icon is hidden."));
    assert!(tray_hidden("linux").starts_with("The system tray icon is hidden."));
    assert!(tray_hidden("windows").starts_with("The notification area icon is hidden."));
    for system in ["mac", "linux", "windows"] {
        assert!(
            tray_hidden(system).contains(&tray_option(system)),
            "{system}"
        );
    }
    assert!(accent_note(true).ends_with("and the app icon in the Dock."));
    assert_eq!(
        accent_note(false),
        "Colours the main button, the current place, and progress."
    );
    assert!(crate::listen::model::speak_note("mac").contains("this Mac"));
    assert!(crate::listen::model::speak_note("linux").contains("this computer"));
    assert!(crate::listen::model::speak_note("windows").contains("this computer"));
}

#[test]
fn the_3d_library_names_the_touchpad_and_the_animation_setting_of_each_system() {
    assert_eq!(
        look_speed_note(true),
        "How far the view turns when you move the mouse, or one finger on the trackpad, while the pointer is locked."
    );
    assert_eq!(
        look_speed_note(false),
        "How far the view turns when you move the mouse, or one finger on the touchpad, while the pointer is locked."
    );
    assert_eq!(
        moving_note("mac"),
        "With Reduce Motion on in System Settings › Accessibility › Display, a glide to a book is a short fade."
    );
    assert_eq!(
        moving_note("linux"),
        "With animations off in the settings of the desktop, a glide to a book is a short fade."
    );
    assert_eq!(
        moving_note("windows"),
        "With Animation effects off in Settings, a glide to a book is a short fade."
    );
}

#[test]
fn a_library_shows_its_books_its_size_and_its_volume() {
    let stats = LibraryStats {
        books: 412,
        size_bytes: 18_400_000_000,
        ..LibraryStats::default()
    };
    assert_eq!(library_size_line(&stats), "412 books · 18.4 GB");
    let shelf = LibraryStats {
        books: 1206,
        size_bytes: 41_000_000_000,
        volume: Some("Shelf".into()),
        ..LibraryStats::default()
    };
    assert_eq!(
        library_size_line(&shelf),
        "1,206 books · 41.0 GB · on “Shelf”"
    );
    let one = LibraryStats {
        books: 1,
        size_bytes: 900_000,
        ..LibraryStats::default()
    };
    assert_eq!(library_size_line(&one), "1 book · 0.9 MB");
}

#[test]
fn a_library_shows_what_compaction_frees_and_when_it_ran() {
    let now = at("2026-10-17");
    let stats = LibraryStats {
        reclaimable_bytes: 140_000_000,
        removed_books: 3,
        compacted_at: Some(at("2026-09-02")),
        ..LibraryStats::default()
    };
    assert_eq!(
        library_compact_line(&stats, now),
        "140 MB to free · last freed 2\u{a0}Sep"
    );
    assert!(stats.can_compact());
    let clean = LibraryStats {
        compacted_at: Some(at("2026-08-14")),
        ..LibraryStats::default()
    };
    assert_eq!(
        library_compact_line(&clean, now),
        "Nothing to free · last freed 14\u{a0}Aug"
    );
    assert!(!clean.can_compact());
    let never = LibraryStats::default();
    assert_eq!(
        library_compact_line(&never, now),
        "Nothing to free · never freed"
    );
    let today = LibraryStats {
        compacted_at: Some(now),
        ..LibraryStats::default()
    };
    assert_eq!(
        library_compact_line(&today, now),
        "Nothing to free · last freed today"
    );
    let last_year = LibraryStats {
        compacted_at: Some(at("2025-12-02")),
        ..LibraryStats::default()
    };
    assert_eq!(
        library_compact_line(&last_year, now),
        "Nothing to free · last freed 2\u{a0}Dec\u{a0}2025"
    );
    let removed = LibraryStats {
        removed_books: 2,
        ..LibraryStats::default()
    };
    assert!(removed.can_compact());
    assert_eq!(compacting_line(40), "Freeing space · 40%");
}

fn kobo(connected: bool) -> KnownDevice {
    KnownDevice {
        key: "kobo:1".into(),
        name: "Kobo Clara 2E".into(),
        custom_name: None,
        model: Some("Kobo Clara 2E".into()),
        volume: "KOBOeReader".into(),
        art: None,
        first_synced: at("2024-03-14"),
        last_synced: Some(at("2026-08-02")),
        books: 34,
        connected: connected.then(|| PathBuf::from("/Volumes/KOBOeReader")),
    }
}

#[test]
fn an_ereader_shows_its_books_and_its_syncs() {
    assert_eq!(
        ereader_line(&kobo(true)),
        "34 books synced · syncing since 14\u{a0}Mar\u{a0}2024"
    );
    assert_eq!(
        ereader_line(&kobo(false)),
        "34 books synced · last synced 2\u{a0}Aug\u{a0}2026"
    );
    let mut new = kobo(false);
    new.last_synced = None;
    new.books = 1;
    assert_eq!(
        ereader_line(&new),
        "1 book synced · syncing since 14\u{a0}Mar\u{a0}2024"
    );
}

fn wordnet(state: DictionaryState) -> DictionaryInfo {
    DictionaryInfo {
        name: "Open English WordNet".into(),
        state,
        downloadable: true,
        download_size: Some(900_000_000),
        disk_size: Some(912_000_000),
        kept: 0,
        installed_at: None,
        language: Some("English".into()),
        attribution: Some(Attribution::default()),
    }
}

#[test]
fn a_dictionary_line_follows_its_state() {
    let now = at("2026-10-17");
    let macos = DictionaryInfo {
        name: "macOS Dictionary".into(),
        state: DictionaryState::Ready,
        downloadable: false,
        download_size: None,
        disk_size: None,
        kept: 0,
        installed_at: None,
        language: None,
        attribution: None,
    };
    assert_eq!(
        dictionary_line(&macos, now),
        DownloadLine::Plain(ryn_api::system::words("On this Mac").into_owned())
    );
    assert_eq!(
        dictionary_line(&wordnet(DictionaryState::NotDownloaded), now),
        DownloadLine::Plain("About 900 MB for offline use".into())
    );
    let mut kept = wordnet(DictionaryState::NotDownloaded);
    kept.kept = 380_000_000;
    assert_eq!(
        dictionary_line(&kept, now),
        DownloadLine::Plain("380 of 900 MB kept. Download goes on from there.".into())
    );
    assert_eq!(
        dictionary_line(
            &wordnet(DictionaryState::Downloading {
                done: 378_000_000,
                total: Some(900_000_000),
                seconds_left: Some(180),
            }),
            now
        ),
        DownloadLine::Progress(0.42, "378 of 900 MB · about 3 min left".into())
    );
    assert_eq!(
        dictionary_line(
            &wordnet(DictionaryState::Downloading {
                done: 10_000_000,
                total: None,
                seconds_left: None,
            }),
            now
        ),
        DownloadLine::Progress(0.0, "10 MB".into())
    );
    assert_eq!(
        dictionary_line(
            &wordnet(DictionaryState::Finishing {
                done: 450_000_000,
                total: 900_000_000,
            }),
            now
        ),
        DownloadLine::Progress(0.5, "Getting it ready · 50%".into())
    );
    let mut ready = wordnet(DictionaryState::Ready);
    ready.installed_at = Some(at("2026-10-12"));
    assert_eq!(
        dictionary_line(&ready, now),
        DownloadLine::Plain(
            ryn_api::system::words("English · 912 MB on this Mac · updated 12\u{a0}Oct")
                .into_owned()
        )
    );
    let mut failed = wordnet(DictionaryState::Failed {
        message: "The download stopped: this Mac went offline.".into(),
    });
    failed.kept = 380_000_000;
    assert_eq!(
        dictionary_line(&failed, now),
        DownloadLine::Error(
            "The download stopped: this Mac went offline. The 380 MB so far are kept.".into()
        )
    );
    failed.kept = 0;
    assert_eq!(
        dictionary_line(&failed, now),
        DownloadLine::Error("The download stopped: this Mac went offline.".into())
    );
}

#[test]
fn two_sizes_share_their_unit() {
    assert_eq!(bytes_of(380_000_000, 900_000_000), "380 of 900 MB");
    assert_eq!(bytes_of(380_000_000, 1_200_000_000), "380 MB of 1.2 GB");
}

fn status() -> ServerStatus {
    ServerStatus {
        enabled: true,
        running: true,
        name: "Sid’s iMac".into(),
        listen: ListenAddress::Network("192.168.1.20".into()),
        port: 7313,
        addresses: vec!["192.168.1.20:7313".into()],
        networks: vec![Network {
            name: "Wi-Fi".into(),
            ip: "192.168.1.20".into(),
        }],
        connected_macs: 2,
        ..ServerStatus::default()
    }
}

#[test]
fn the_server_line_says_running_and_counts_devices() {
    assert_eq!(
        server_state_line(&status()),
        "Running · 2 devices connected"
    );
    let mut asks = status();
    asks.requests = 1;
    assert_eq!(
        server_state_line(&asks),
        "Running · 2 devices connected · 1 asks to connect"
    );
    let mut off = status();
    off.enabled = false;
    assert_eq!(server_state_line(&off), "Off");
    assert_eq!(
        this_mac_address(&status()).as_deref(),
        Some("192.168.1.20:7313")
    );
    let mut closed = status();
    closed.addresses.clear();
    assert_eq!(this_mac_address(&closed), None);
}

#[test]
fn the_note_of_the_switch_says_where_the_server_runs() {
    let mut background = status();
    background.background = true;
    let place = if ryn_text::SYSTEM == "mac" {
        "this Mac"
    } else {
        "this computer"
    };
    assert_eq!(
        server_note(&background),
        format!(
            "Other devices can open the libraries of {place}. It keeps running when you quit Readwyn, and starts at login."
        )
    );
    assert_eq!(
        server_note(&status()),
        format!(
            "Other devices can open the libraries of {place} while Readwyn is open. Turn Readwyn server off and on again to keep it running when you quit."
        )
    );
}

#[test]
fn the_switch_says_when_only_this_mac_can_reach_the_server() {
    let place = if ryn_text::SYSTEM == "mac" {
        "this Mac"
    } else {
        "this computer"
    };
    assert_eq!(listen_note(&status()), None);
    let mut only = status();
    only.listen = ListenAddress::ThisMac;
    assert_eq!(
        listen_note(&only).map(str::to_owned),
        Some(format!(
            "Only {place} can reach the server now. To share the libraries with another device, choose the network of {place} in “Network”."
        ))
    );
    only.enabled = false;
    assert_eq!(listen_note(&only), None);
}

fn mac(connected: bool, last: Option<Timestamp>) -> PairedMac {
    PairedMac {
        id: "a".into(),
        name: "Old MacBook Pro".into(),
        level: Level::Reading,
        connected,
        last_connected: last,
        paired_at: Timestamp(0),
    }
}

#[test]
fn a_paired_device_says_when_it_connected_last() {
    let now = at("2026-10-17");
    assert_eq!(device_seen_line(&mac(true, None), now), "Connected");
    assert_eq!(
        device_seen_line(&mac(false, Some(Timestamp(now.0 - 3_600_000))), now),
        "Last connected today"
    );
    assert_eq!(
        device_seen_line(&mac(false, Some(Timestamp(now.0 - DAY))), now),
        "Last connected yesterday"
    );
    assert_eq!(
        device_seen_line(&mac(false, Some(Timestamp(now.0 - 3 * DAY))), now),
        "Last connected 3 days ago"
    );
    assert_eq!(
        device_seen_line(&mac(false, Some(Timestamp(now.0 - 22 * DAY))), now),
        "Last connected 3 weeks ago"
    );
    assert_eq!(
        device_seen_line(&mac(false, Some(Timestamp(now.0 - 7 * DAY))), now),
        "Last connected 1 week ago"
    );
    assert_eq!(
        device_seen_line(&mac(false, Some(at("2026-02-03"))), now),
        "Last connected 3\u{a0}Feb"
    );
    assert_eq!(device_seen_line(&mac(false, None), now), "Never connected");
    assert_eq!(requested_when(now, now), "Just now");
    assert_eq!(
        requested_when(Timestamp(now.0 - 5 * 60_000), now),
        "5 min ago"
    );
    assert_eq!(
        requested_when(Timestamp(now.0 - 2 * DAY), now),
        "2 days ago"
    );
}

#[test]
fn the_pairing_sheet_shows_the_open_code_or_the_closed_code() {
    let now = at("2026-10-14");
    let mut code = ryn_api::PairingCode {
        code: "482913".into(),
        level: Level::Reading,
        expires: Timestamp(now.0 + 1),
        name: "Sid’s iMac".into(),
        addresses: vec!["192.168.1.20:7313".into()],
    };
    let mut macs = ryn_api::ConnectedMacs::default();
    assert_eq!(
        sheet_code(&code, &macs, now),
        SheetCode {
            code: "482 913".into(),
            closed: None,
            foot: "Waiting for the other device…",
        }
    );
    macs.codes_closed = true;
    assert_eq!(
        sheet_code(&code, &macs, now),
        SheetCode {
            code: "482 913".into(),
            closed: Some("Too many wrong codes. Make a new code."),
            foot: "No code is open.",
        }
    );
    macs.codes_closed = false;
    code.expires = now;
    assert_eq!(
        sheet_code(&code, &macs, now),
        SheetCode {
            code: "482 913".into(),
            closed: Some("This code has expired. Make a new code."),
            foot: "No code is open.",
        }
    );
}

#[test]
fn this_mac_counts_its_libraries() {
    assert_eq!(this_mac_libraries_line(0), "No libraries yet");
    assert_eq!(this_mac_libraries_line(1), "1 library");
    assert_eq!(this_mac_libraries_line(3), "3 libraries");
}

#[test]
fn the_ask_action_names_the_next_level() {
    assert_eq!(
        ask_action(Level::Reading, "Sid’s iMac"),
        Some(("Ask Sid’s iMac for Admin access…".into(), true))
    );
    assert_eq!(
        ask_action(Level::Guest, "Sid’s iMac"),
        Some(("Ask for Read access…".into(), false))
    );
    assert_eq!(ask_action(Level::Admin, "Sid’s iMac"), None);
}

#[test]
fn the_sliders_map_to_the_reader_settings() {
    let mut settings = ReaderSettings::default();
    assert!((size_share(settings.size()) - 7.0 / 24.0).abs() < 1e-4);
    settings.font_size = Some(ReaderSettings::MAX_FONT_SIZE);
    assert_eq!(size_share(settings.size()), 1.0);
    assert_eq!(size_at(0.0), ReaderSettings::MIN_FONT_SIZE);
    assert_eq!(size_at(1.0), ReaderSettings::MAX_FONT_SIZE);
    assert_eq!(size_at(0.3), 19.0);
    assert_eq!(size_at(-1.0), ReaderSettings::MIN_FONT_SIZE);
    assert_eq!(stop_at(0.0, 3), 0);
    assert_eq!(stop_at(0.3, 3), 1);
    assert_eq!(stop_at(0.8, 3), 2);
    assert_eq!(stop_at(2.0, 3), 2);
    assert_eq!(stop_share(1, 3), 0.5);
    assert_eq!(stop_share(2, 3), 1.0);
}

#[test]
fn the_version_line_has_the_build() {
    assert_eq!(
        version_line("1.0", Some("2026.10")),
        "Version 1.0 (2026.10)"
    );
    assert_eq!(version_line("1.0", None), "Version 1.0");
    assert_eq!(version_line("1.0", Some("1.0")), "Version 1.0");
}

#[test]
fn the_version_line_shows_the_year_and_month_of_a_build_with_a_time() {
    assert_eq!(
        version_line("1.0", Some("2026.11.161430")),
        "Version 1.0 (2026.11)"
    );
}

#[test]
fn goodreads_says_what_it_shares() {
    assert_eq!(
        service_scope("goodreads"),
        Some("shelves, ratings, reviews and dates read")
    );
    assert_eq!(service_scope("other"), None);
}

#[test]
fn a_reader_app_shows_when_it_connected_last() {
    let now = Timestamp(20_000 * 86_400_000 + 3_600_000);
    let app = |last: Option<i64>| ryn_api::ReaderApp {
        id: "a".into(),
        name: "Boox".into(),
        user: "boox".into(),
        added_at: Timestamp(0),
        last_connected: last.map(Timestamp),
        currently_reading: false,
    };
    assert_eq!(reader_app_seen_line(&app(None), now), "Never connected");
    assert_eq!(
        reader_app_seen_line(&app(Some(now.0 - 60_000)), now),
        "Last connected today"
    );
    assert_eq!(
        reader_app_seen_line(&app(Some(now.0 - 86_400_000)), now),
        "Last connected yesterday"
    );
}

#[test]
fn the_libraries_are_on_this_mac_or_on_the_device_that_shows() {
    assert_eq!(
        libraries_place(&Connection::this_mac("This Mac")),
        ryn_api::system::text("On this Mac")
    );
    assert_eq!(libraries_place(&remote(Level::Admin)), "On Sid’s iMac");
}

#[test]
fn a_reading_service_is_connected_connecting_or_not_connected() {
    let mut goodreads = ServiceInfo {
        id: "goodreads".into(),
        name: "Goodreads".into(),
        connected: false,
        unreadable: false,
        last_synced: None,
        developer_key: ryn_api::DeveloperKeyState::NotNeeded,
    };
    assert_eq!(service_step(&goodreads, None), ServiceStep::NotConnected);
    assert_eq!(
        service_step(&goodreads, Some("storygraph")),
        ServiceStep::NotConnected
    );
    assert_eq!(
        service_step(&goodreads, Some("goodreads")),
        ServiceStep::Connecting
    );
    goodreads.connected = true;
    assert_eq!(
        service_step(&goodreads, Some("goodreads")),
        ServiceStep::Connected("Connected · shelves, ratings, reviews and dates read".into())
    );
    goodreads.id = "other".into();
    assert_eq!(
        service_step(&goodreads, None),
        ServiceStep::Connected("Connected".into())
    );
}

#[test]
fn the_tier_menu_checks_the_stored_choice() {
    let automatic = Library3dState::default();
    let items = tier_items(&automatic, 412);
    assert_eq!(
        items.iter().map(|i| (i.tier, i.chosen)).collect::<Vec<_>>(),
        vec![
            (None, true),
            (Some(Tier::Gallery), false),
            (Some(Tier::Hall), false),
        ]
    );
    assert_eq!(
        items.iter().map(|i| i.label.clone()).collect::<Vec<_>>(),
        crate::library3d::state::tier_menu(&automatic, 412)
            .into_iter()
            .map(|(_, label)| label)
            .collect::<Vec<_>>()
    );
    let hall = Library3dState {
        chosen: Some(Tier::Hall.id().into()),
        ..Library3dState::default()
    };
    assert_eq!(
        tier_items(&hall, 412)
            .iter()
            .map(|i| i.chosen)
            .collect::<Vec<_>>(),
        vec![false, false, true]
    );
}

#[test]
fn one_escape_closes_the_innermost_item() {
    let mut apps = ReaderAppsState::default();
    let mut state = SettingsState::default();
    assert_eq!(state.escape_target(false, &apps), SettingsEscape::Nothing);

    apps.sheet = Some(crate::settings::reader_apps::ReaderAppSheet::Add {
        currently_reading: false,
    });
    assert_eq!(
        state.escape_target(false, &apps),
        SettingsEscape::ReaderAppSheet
    );
    state.pairing = Some(ryn_api::PairingCode {
        code: "482913".into(),
        level: Level::Reading,
        expires: Timestamp(0),
        name: "Sid’s iMac".into(),
        addresses: Vec::new(),
    });
    assert_eq!(state.escape_target(false, &apps), SettingsEscape::Pairing);
    state.editing = Some(Editing::NewLibrary);
    assert_eq!(state.escape_target(false, &apps), SettingsEscape::Editing);
    state.confirm = Some(Confirm::RemoveDevice {
        id: "d".into(),
        name: "Kobo".into(),
    });
    assert_eq!(state.escape_target(false, &apps), SettingsEscape::Confirm);
    assert_eq!(state.escape_target(true, &apps), SettingsEscape::Menu);
}

#[test]
fn the_tier_menu_checks_automatic_once_the_library_grew_past_the_choice() {
    for chosen in [Tier::Home, Tier::Nook] {
        let stored = Library3dState {
            chosen: Some(chosen.id().into()),
            ..Library3dState::default()
        };
        assert_eq!(
            tier_items(&stored, 412)
                .iter()
                .map(|i| (i.tier, i.chosen))
                .collect::<Vec<_>>(),
            vec![
                (None, true),
                (Some(Tier::Gallery), false),
                (Some(Tier::Hall), false),
            ],
            "chosen {chosen:?}"
        );
    }
}

#[test]
fn an_arrow_key_moves_a_slider_one_step_and_stops_at_its_ends() {
    assert_eq!(stepped_share(0.5, 2, 1), 1.0);
    assert_eq!(stepped_share(1.0, 2, 1), 1.0);
    assert_eq!(stepped_share(0.5, 2, -1), 0.0);
    assert_eq!(stepped_share(0.0, 2, -1), 0.0);
    assert_eq!(stepped_share(0.26, 4, 1), 0.5);
    assert_eq!(stepped_share(0.3, 0, 1), 0.3);
}

#[test]
fn reading_services_is_a_tab_after_e_readers() {
    let at = |tab: Tab| Tab::ALL.iter().position(|t| *t == tab);
    assert_eq!(Tab::ALL.len(), 9);
    assert_eq!(at(Tab::Services), at(Tab::Ereaders).map(|i| i + 1));
    assert_eq!(at(Tab::Devices), at(Tab::Services).map(|i| i + 1));
    assert_eq!(Tab::Services.label(), "Reading services");
}

#[test]
fn the_tab_reading_says_that_it_holds_the_voices() {
    assert!(Tab::Reading.spoken().is_some_and(|s| s.contains("voices")));
}

#[test]
fn every_tab_says_what_it_holds() {
    for tab in Tab::ALL {
        let holds = tab.spoken().unwrap_or_default();
        assert!(!holds.is_empty(), "{tab:?} says only its name");
        assert_ne!(holds, tab.label(), "{tab:?}");
    }
    let says = |tab: Tab, words: &str| {
        let holds = tab.spoken().unwrap_or_default();
        assert!(holds.contains(words), "{tab:?}: {holds:?}");
    };
    says(Tab::Language, "fonts");
    says(Tab::Libraries, "Rename");
    says(Tab::Libraries, "create libraries");
    says(Tab::Ereaders, "e-reader");
    says(Tab::Services, "Goodreads");
    says(Tab::Services, "developer key");
    says(Tab::Library3d, "space");
    says(Tab::Devices, "another computer");
    says(Tab::Devices, "pairing");
}

#[test]
fn a_reading_service_without_a_developer_key_needs_one() {
    let mut goodreads = ServiceInfo {
        id: "goodreads".into(),
        name: "Goodreads".into(),
        connected: false,
        unreadable: false,
        last_synced: None,
        developer_key: ryn_api::DeveloperKeyState::Missing,
    };
    assert_eq!(service_step(&goodreads, None), ServiceStep::NeedsKey);
    assert_eq!(
        service_step(&goodreads, Some("goodreads")),
        ServiceStep::NeedsKey
    );
    goodreads.developer_key = ryn_api::DeveloperKeyState::Configured;
    assert_eq!(service_step(&goodreads, None), ServiceStep::NotConnected);
}

#[test]
fn a_reading_service_that_refused_the_access_offers_connect_again() {
    let after = |service: &str, kind: ryn_api::ErrorKind| {
        let mut state = SettingsState::default();
        state.apply_begin_connect("goodreads".into());
        state.apply_finish_connect_failed(service, ryn_api::ApiError::new(kind, "It failed."));
        assert_eq!(state.message.as_deref(), Some("It failed."));
        state.connecting
    };
    assert_eq!(after("goodreads", ryn_api::ErrorKind::NotConnected), None);
    assert_eq!(after("goodreads", ryn_api::ErrorKind::Invalid), None);
    assert_eq!(
        after("goodreads", ryn_api::ErrorKind::Other).as_deref(),
        Some("goodreads")
    );
    assert_eq!(
        after("readwise", ryn_api::ErrorKind::NotConnected).as_deref(),
        Some("goodreads")
    );
}

#[test]
fn escape_closes_the_sheet_of_a_developer_key_after_the_items_over_it() {
    let apps = ReaderAppsState::default();
    let mut state = SettingsState::default();
    state.service_key.open(&ServiceInfo {
        id: "goodreads".into(),
        name: "Goodreads".into(),
        connected: false,
        unreadable: false,
        last_synced: None,
        developer_key: ryn_api::DeveloperKeyState::Missing,
    });
    assert_eq!(
        state.escape_target(false, &apps),
        SettingsEscape::ServiceKeySheet
    );
    assert_eq!(state.escape_target(true, &apps), SettingsEscape::Menu);
}

#[test]
fn a_connection_that_another_window_finished_does_not_come_back_after_a_disconnect() {
    let service = |connected| ryn_api::ServiceInfo {
        id: "goodreads".into(),
        name: "Goodreads".into(),
        connected,
        unreadable: false,
        last_synced: None,
        developer_key: ryn_api::DeveloperKeyState::Configured,
    };
    let mut state = SettingsState::default();
    state.apply_begin_connect("goodreads".into());
    state.apply_services(vec![service(false)]);
    assert_eq!(state.connecting.as_deref(), Some("goodreads"));
    state.apply_services(vec![service(true)]);
    state.apply_services(vec![service(false)]);
    let step = service_step(&state.services[0], state.connecting.as_deref());
    assert_eq!(step, ServiceStep::NotConnected);
}
