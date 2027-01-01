use ryn_api::{ApiError, PairedMac, PairingCode, ServerStatus};

use super::*;
use crate::settings::notices::Setting;
use crate::settings::state::Tab;

#[test]
fn a_request_has_the_level_of_its_menu_or_of_a_request() {
    let mut state = SettingsState::default();
    assert_eq!(state.request_level("a"), Level::Reading);
    state.set_request_level("a".to_owned(), Level::Guest);
    state.set_request_level("a".to_owned(), Level::Admin);
    assert_eq!(state.request_level("b"), Level::Reading);
    assert_eq!(
        state.request_answer("a".to_owned(), Timestamp(5), true),
        RequestAnswer {
            id: "a".to_owned(),
            at: Timestamp(5),
            allow: true,
            level: Level::Admin,
        }
    );
}

#[test]
fn a_refused_answer_shows_its_message() {
    let mut state = SettingsState::default();
    state.answer_asked(Answered::pairing(&air_request(), true, Level::Reading));
    let answer = state
        .notices
        .begin(Setting::PairRequest("a").of_this_computer());
    state.apply_answer(&answer, Err(ApiError::invalid("Another request came.")));
    assert_eq!(
        state.notices.message().as_deref(),
        Some("Another request came.")
    );
    assert_eq!(state.answer_spoken(), None);

    let mut state = SettingsState::default();
    let answer = state
        .notices
        .begin(Setting::PairRequest("a").of_this_computer());
    state.apply_answer(&answer, Ok(()));
    assert_eq!(state.notices.message(), None);
}

#[test]
fn a_port_field_takes_a_port_only() {
    let mut state = SettingsState::default();
    assert_eq!(state.typed_port(" 7313 "), Some(7313));
    assert_eq!(state.message, None);
    for typed in ["seven", "65536", ""] {
        state.message = None;
        assert_eq!(state.typed_port(typed), None, "{typed:?}");
        assert_eq!(
            state.message.as_deref(),
            Some("The port is a number from 1 to 65535."),
            "{typed:?}"
        );
        assert_eq!(state.notices.message(), None, "a typed value is no failure");
    }
}

#[test]
fn a_port_keeps_the_address_of_the_server() {
    let mut state = SettingsState::default();
    assert_eq!(
        state.listen_request("7313"),
        Some(ListenRequest {
            address: ListenAddress::ThisMac,
            port: 7313,
        })
    );
    state.server = Some(ServerStatus {
        listen: ListenAddress::AllNetworks,
        ..ServerStatus::default()
    });
    assert_eq!(
        state.listen_request("80"),
        Some(ListenRequest {
            address: ListenAddress::AllNetworks,
            port: 80,
        })
    );
}

#[test]
fn the_fields_of_a_connection_take_their_text() {
    assert_eq!(typed_address("   "), None);
    assert_eq!(typed_address(" a:1 ").as_deref(), Some("a:1"));
    assert_eq!(typed_code("12 a-34"), "1234");
}

#[test]
fn connect_needs_an_address_that_does_not_show_yet() {
    let this_mac = Connection::this_mac("This Mac");
    assert!(!can_connect(&this_mac, "  "));
    assert!(can_connect(&this_mac, " a:1 "));
    let mut other = Connection {
        target: Target::AnotherMac {
            address: "a:1".to_owned(),
        },
        ..Connection::default()
    };
    assert!(!can_connect(&other, " a:1 "));
    assert!(can_connect(&other, "b:2"));
    other.state = LinkState::NoAnswer;
    assert!(can_connect(&other, " a:1 "), "a new try");
}

#[test]
fn a_pairing_starts_and_ends_without_a_newly_paired_device() {
    let mut state = SettingsState {
        newly_paired: Some("old".to_owned()),
        ..Default::default()
    };
    state.begin_pairing(Level::Admin);
    assert_eq!(state.pairing_level, Level::Admin);
    assert_eq!(state.newly_paired, None);

    let code = PairingCode {
        code: "482913".to_owned(),
        level: Level::Admin,
        expires: Timestamp(1_000_000),
        name: "This Mac".to_owned(),
        addresses: Vec::new(),
    };
    state.apply_pairing_code(code.clone());
    assert_eq!(state.pairing.as_ref(), Some(&code));
    assert!(state.pairing_since.is_some());

    state.newly_paired = Some("new".to_owned());
    state.end_pairing();
    assert_eq!(state.pairing, None);
    assert_eq!(state.pairing_since, None);
    assert_eq!(state.newly_paired, None);
}

fn another(state: ryn_api::LinkState) -> Connection {
    Connection {
        target: Target::AnotherMac {
            address: "192.168.1.20:7313".to_owned(),
        },
        state,
        name: "Sid’s iMac".to_owned(),
        ..Connection::default()
    }
}

#[test]
fn a_pairing_needs_six_digits_and_waits_for_the_one_that_runs() {
    assert!(!code_complete("12 34 5"));
    assert!(!code_complete("abcdef"));
    assert!(code_complete("1234567"));

    let mut state = SettingsState::default();
    assert_eq!(state.begin_pair_with_code("48291"), None);
    assert!(!state.pairing_runs);
    assert_eq!(
        state.begin_pair_with_code("482 913").as_deref(),
        Some("482913")
    );
    assert!(!state.can_pair("482914"));
    assert_eq!(state.begin_pair_with_code("482914"), None);
    state.pairing_runs = false;
    assert!(state.can_pair("482914"));
}

#[test]
fn the_devices_tab_shows_its_mark_while_a_request_waits_on_this_mac() {
    let mut state = SettingsState::default();
    assert!(!state.devices_waiting());
    let one_waits = Some(ServerStatus {
        access_requests: 1,
        ..ServerStatus::default()
    });
    state.apply_server_status(Tab::Reading, one_waits);
    assert!(state.devices_waiting());
    state.apply_server_status(Tab::Devices, Some(ServerStatus::default()));
    assert!(
        state.devices_waiting(),
        "a late status goes over the newer one that the tab loads"
    );
    state.connection = another(ryn_api::LinkState::Connected);
    assert!(!state.devices_waiting());
    state.connection = another(ryn_api::LinkState::Waiting);
    assert!(state.devices_waiting());
    state.apply_server_status(Tab::Reading, Some(ServerStatus::default()));
    assert!(!state.devices_waiting(), "the request has its answer");
}

#[test]
fn the_server_of_this_mac_shows_until_the_other_device_shows() {
    let mut state = SettingsState::default();
    assert!(state.shows_server_of_this_mac());
    for link in [
        ryn_api::LinkState::NoAnswer,
        ryn_api::LinkState::NeedsPairing,
        ryn_api::LinkState::Waiting,
        ryn_api::LinkState::Denied,
        ryn_api::LinkState::Removed,
    ] {
        let name = format!("{link:?}");
        state.connection = another(link);
        assert!(state.shows_server_of_this_mac(), "{name}");
    }
    for link in [
        ryn_api::LinkState::Connected,
        ryn_api::LinkState::Unreachable,
    ] {
        let name = format!("{link:?}");
        state.connection = another(link);
        assert!(!state.shows_server_of_this_mac(), "{name}");
    }
}

#[test]
fn this_mac_asks_before_it_leaves_a_device_that_shows() {
    let mut state = SettingsState {
        choosing_another: true,
        ..Default::default()
    };
    assert_eq!(state.choose_this_mac(), ThisMacChoice::Chosen);
    assert!(!state.choosing_another);
    state.connection = another(ryn_api::LinkState::Waiting);
    state.choosing_another = true;
    assert_eq!(state.choose_this_mac(), ThisMacChoice::UseThisMac);
    assert!(state.choosing_another);
    state.connection = another(ryn_api::LinkState::Unreachable);
    assert_eq!(
        state.choose_this_mac(),
        ThisMacChoice::Confirm(Confirm::Disconnect {
            name: "Sid’s iMac".to_owned()
        })
    );
}

#[test]
fn listen_on_offers_this_mac_all_networks_and_each_network() {
    let status = ServerStatus {
        listen: ListenAddress::AllNetworks,
        port: 7313,
        networks: vec![ryn_api::Network {
            name: "Wi-Fi".to_owned(),
            ip: "192.168.1.20".to_owned(),
        }],
        ..ServerStatus::default()
    };
    let choices = listen_choices(&status);
    let texts: Vec<&str> = choices.iter().map(|c| c.text.as_str()).collect();
    assert_eq!(
        texts,
        [
            ryn_api::system::text("This Mac only"),
            "All networks",
            "Wi-Fi · 192.168.1.20"
        ]
    );
    let chosen: Vec<bool> = choices.iter().map(|c| c.chosen).collect();
    assert_eq!(chosen, [false, true, false]);
    assert_eq!(
        choices[2].request,
        ListenRequest {
            address: ListenAddress::Network("192.168.1.20".to_owned()),
            port: 7313,
        }
    );
}

#[test]
fn an_access_answer_gives_the_level_that_the_device_asked_for() {
    let request = AccessRequest {
        id: "m".to_owned(),
        name: "iMac".to_owned(),
        current: Level::Guest,
        level: Level::Admin,
        at: Timestamp(9),
    };
    assert_eq!(
        access_answer(&request, true),
        AccessAnswer {
            id: "m".to_owned(),
            allow: true,
            level: Level::Admin,
            at: Timestamp(9),
        }
    );
    assert!(!access_answer(&request, false).allow);
    assert_eq!(asks_for_line(&request), "\u{a0}asks for Admin access");
    assert_eq!(
        access_request_line(&request, Timestamp(9)),
        "Guest now · Just now"
    );
}

#[test]
fn the_lines_of_other_devices_name_the_device() {
    let this_mac = ryn_api::system::text("this Mac");
    assert_eq!(access_set_on("iMac"), "Set on iMac");
    assert_eq!(
        found_line("iMac"),
        format!("Found iMac. It needs to know {this_mac} first.")
    );
    assert_eq!(forget_label("iMac"), "Forget iMac…");
    assert_eq!(
        ask_to_pair_label("iMac"),
        format!("Ask iMac to allow {this_mac} instead")
    );
    assert_eq!(waiting_title("iMac"), "Waiting for iMac");
    assert_eq!(
        asked_line("iMac", Level::Admin),
        "You asked iMac for Admin access. The answer comes there."
    );
    assert_eq!(
        offline_note("iMac"),
        "Turn on “Available offline” in the … menu of a book. Progress, highlights and notes made offline go to iMac when it is back."
    );
    assert_eq!(paired_line("iPad"), "iPad is paired.");
}

#[test]
fn the_card_of_a_device_says_whether_it_can_be_reached() {
    assert_eq!(
        remote_line(&another(ryn_api::LinkState::Connected)),
        "Connected · 192.168.1.20:7313"
    );
    assert_eq!(
        remote_line(&another(ryn_api::LinkState::Unreachable)),
        "Can’t reach · 192.168.1.20:7313"
    );
}

#[test]
fn the_spoken_state_of_a_device_has_no_address() {
    assert_eq!(
        remote_state_spoken(&another(ryn_api::LinkState::Connected)),
        "Connected"
    );
    assert_eq!(
        remote_state_spoken(&another(ryn_api::LinkState::Unreachable)),
        "Can’t reach it"
    );
}

#[test]
fn the_code_boxes_show_six_digits_and_the_next_box() {
    assert_eq!(
        code_boxes(""),
        CodeBoxes {
            digits: Vec::new(),
            current: 0,
        }
    );
    assert_eq!(
        code_boxes("12 a-3"),
        CodeBoxes {
            digits: vec!['1', '2', '3'],
            current: 3,
        }
    );
    assert_eq!(
        code_boxes("1234567"),
        CodeBoxes {
            digits: vec!['1', '2', '3', '4', '5', '6'],
            current: 5,
        }
    );
}

#[test]
fn another_device_offers_itself_by_the_state_of_the_server() {
    let mut state = SettingsState::default();
    assert!(!state.another_chosen());
    assert_eq!(state.this_mac_line(), None);
    assert_eq!(
        state.another_device(),
        AnotherDevice::Option {
            line: "Read from a device that keeps your libraries. Readwyn server does not need to be on."
        }
    );
    state.server = Some(ServerStatus {
        enabled: true,
        ..ServerStatus::default()
    });
    assert_eq!(
        state.another_device(),
        AnotherDevice::Option {
            line: "Read from a device that keeps your libraries. The libraries here stay as they are."
        }
    );
    state.choosing_another = true;
    assert!(state.another_chosen());
    assert_eq!(
        state.another_device(),
        AnotherDevice::Entry {
            code: false,
            waiting: false,
        }
    );
}

#[test]
fn another_device_shows_its_card_its_code_entry_or_its_wait() {
    let mut state = SettingsState {
        this_mac_libraries: Some(2),
        connection: another(ryn_api::LinkState::Connected),
        ..Default::default()
    };
    assert!(state.another_chosen());
    assert_eq!(state.this_mac_line().as_deref(), Some("2 libraries"));
    assert_eq!(
        state.another_device(),
        AnotherDevice::Card {
            pending: None,
            fault: None,
        }
    );
    state.pending.books = 1;
    assert_eq!(
        state.another_device(),
        AnotherDevice::Card {
            pending: None,
            fault: None,
        }
    );
    state.connection = another(ryn_api::LinkState::Unreachable);
    assert_eq!(
        state.another_device(),
        AnotherDevice::Card {
            pending: Some("Progress in 1 book goes to Sid’s iMac when it is back.".to_owned()),
            fault: None,
        }
    );
    for link in [
        LinkState::NeedsPairing,
        LinkState::Removed,
        LinkState::Denied,
    ] {
        let name = format!("{link:?}");
        state.connection = another(link);
        assert_eq!(
            state.another_device(),
            AnotherDevice::Entry {
                code: true,
                waiting: false,
            },
            "{name}"
        );
    }
    state.connection.sent_nothing = true;
    assert_eq!(
        state.another_device(),
        AnotherDevice::Entry {
            code: false,
            waiting: false,
        }
    );
    state.connection = another(ryn_api::LinkState::Waiting);
    assert_eq!(
        state.another_device(),
        AnotherDevice::Entry {
            code: false,
            waiting: true,
        }
    );
}

#[test]
fn the_kind_of_a_mac_follows_its_name() {
    assert_eq!(mac_kind("Sid’s MacBook Air"), MacKind::MacBook);
    assert_eq!(mac_kind("Old MACBOOK Pro"), MacKind::MacBook);
    assert_eq!(mac_kind("Studio Mac mini"), MacKind::MacMini);
    assert_eq!(mac_kind("Living room iMac"), MacKind::Display);
    assert_eq!(mac_kind("Studio Display"), MacKind::Display);
    assert_eq!(mac_kind("Mac Studio"), MacKind::Mac);
    assert_eq!(mac_kind("Kitchen"), MacKind::Mac);
}

fn air_request() -> PairRequest {
    PairRequest {
        id: "air".to_owned(),
        name: "Sid’s MacBook Air".to_owned(),
        address: "192.168.1.31".to_owned(),
        number: "731054".to_owned(),
        at: Timestamp(0),
    }
}

#[test]
fn a_request_to_pair_says_its_name_and_allow_says_its_number() {
    let request = air_request();
    assert_eq!(
        request_row_spoken(&request, Timestamp(30_000)),
        "Sid’s MacBook Air asks to connect. Just now."
    );
    assert_eq!(
        allow_request_spoken(&request),
        "Pairing number 731 054. Allow only if Sid’s MacBook Air shows the same number."
    );
}

#[test]
fn your_access_says_its_level_and_what_it_allows() {
    assert_eq!(
        your_access_spoken(Level::Reading),
        "Your access: Read. Read, keep your place, highlight, keep books offline and sync an \
         e-reader."
    );
}

#[test]
fn an_answered_request_gives_the_focus_to_its_device_once_its_row_goes() {
    let mut state = SettingsState::default();
    let request = air_request();
    state.macs.requests.push(request.clone());
    state.answer_asked(Answered::pairing(&request, true, Level::Reading));
    state.note_answered_rows();
    assert_eq!(state.answer_focus(), None, "the row shows");
    assert_eq!(state.answer_spoken(), None, "no answer came back yet");
    let answer = state
        .notices
        .begin(Setting::PairRequest("a").of_this_computer());
    state.apply_answer(&answer, Ok(()));
    assert_eq!(
        state.answer_spoken().as_deref(),
        Some("Sid’s MacBook Air is paired, with Read access.")
    );
    state.macs.requests.clear();
    state.macs.macs.push(PairedMac {
        id: "air".to_owned(),
        name: "Sid’s MacBook Air".to_owned(),
        level: Level::Reading,
        connected: false,
        last_connected: None,
        paired_at: Timestamp(1),
    });
    state.note_answered_rows();
    assert_eq!(
        state.answer_focus(),
        Some(AnswerFocus::Device("Sid’s MacBook Air".to_owned()))
    );
}

#[test]
fn a_denied_request_gives_the_focus_to_pair_a_device() {
    let mut state = SettingsState::default();
    let request = air_request();
    state.answer_asked(Answered::pairing(&request, false, Level::Reading));
    let answer = state
        .notices
        .begin(Setting::PairRequest("a").of_this_computer());
    state.apply_answer(&answer, Ok(()));
    state.note_answered_rows();
    assert_eq!(state.answer_focus(), Some(AnswerFocus::PairButton));
    assert_eq!(
        state.answer_spoken().as_deref(),
        Some("Sid’s MacBook Air is not paired.")
    );
}

#[test]
fn an_answered_access_request_says_the_level_after_it() {
    let request = AccessRequest {
        id: "ipad".to_owned(),
        name: "Sid’s iPad".to_owned(),
        current: Level::Reading,
        level: Level::Admin,
        at: Timestamp(0),
    };
    let mut allowed = Answered::access(&request, true);
    allowed.done = true;
    assert_eq!(
        answered_spoken(&allowed),
        "Sid’s iPad now has Admin access."
    );
    let denied = Answered::access(&request, false);
    assert_eq!(answered_spoken(&denied), "Sid’s iPad keeps Read access.");
    assert_eq!(
        access_request_row_spoken(&request, Timestamp(30_000)),
        "Sid’s iPad asks for Admin access. Just now. Its access now: Read."
    );
}

#[test]
fn the_switch_moves_at_once_and_says_that_the_server_starts() {
    let mut state = SettingsState {
        server: Some(ServerStatus::default()),
        ..SettingsState::default()
    };
    assert!(!state.server_switch_on());
    assert_eq!(state.server_switch_line(), None);
    state.begin_server_switch(true);
    assert!(state.server_switch_on());
    assert_eq!(state.server_switch_line(), Some("Starting…"));
    let switch = state.notices.begin(Setting::Server.of_this_computer());
    state.apply_server_switch(&switch, Ok(()));
    state.end_server_switch();
    assert_eq!(state.server_switch_line(), Some("Starting…"));
    state.server = Some(ServerStatus {
        enabled: true,
        ..ServerStatus::default()
    });
    state.end_server_switch();
    assert!(state.server_switch_on());
    assert_eq!(state.server_switch_line(), None);
    state.begin_server_switch(false);
    assert!(!state.server_switch_on());
    assert_eq!(state.server_switch_line(), Some("Stopping…"));
}

#[test]
fn a_failed_switch_shows_the_setting_and_the_message() {
    let mut state = SettingsState {
        server: Some(ServerStatus::default()),
        ..SettingsState::default()
    };
    state.begin_server_switch(true);
    let switch = state.notices.begin(Setting::Server.of_this_computer());
    state.apply_server_switch(&switch, Err(ApiError::invalid("The server cannot start.")));
    assert!(!state.server_switch_on());
    assert_eq!(state.server_switch_line(), None);
    assert_eq!(
        state.notices.message().as_deref(),
        Some("The server cannot start.")
    );
}

#[test]
fn a_fault_of_this_mac_shows_under_the_card_of_a_connected_mac() {
    let mut connection = another(ryn_api::LinkState::Connected);
    connection.message = Some("The disk is full. Make space on the disk, then try again.".into());
    let mut state = SettingsState {
        connection,
        ..Default::default()
    };
    assert_eq!(
        state.another_device(),
        AnotherDevice::Card {
            pending: None,
            fault: Some("The disk is full. Make space on the disk, then try again.".into()),
        }
    );
    state.connection.state = ryn_api::LinkState::Unreachable;
    assert!(matches!(
        state.another_device(),
        AnotherDevice::Card { fault: None, .. }
    ));
}

fn server_row(status: Option<&ServerStatus>) -> (String, bool, &'static str) {
    let row = server_while_remote(status);
    (row.line, row.fault, row.note)
}

#[test]
fn the_server_row_of_another_device_says_what_the_server_of_this_mac_does() {
    let text = ryn_api::system::text;
    let off = (
        text("Off while this Mac shows another device’s libraries.").to_owned(),
        false,
        text(
            "The server shares the libraries of this Mac. Choose This Mac above to turn it on \
             and pair devices.",
        ),
    );
    assert_eq!(server_row(None), off);
    let mut status = ServerStatus::default();
    assert_eq!(server_row(Some(&status)), off);

    status.enabled = true;
    status.listen = ListenAddress::AllNetworks;
    assert_eq!(
        server_row(Some(&status)),
        (
            text("On. Other devices can still open the libraries of this Mac.").to_owned(),
            false,
            text(
                "The server shares the libraries of this Mac. Choose This Mac above to turn it \
                 off or to pair devices.",
            ),
        )
    );
}

#[test]
fn the_server_row_of_another_device_says_that_no_other_device_reaches_this_mac() {
    let text = ryn_api::system::text;
    let note = text(
        "Choose This Mac above to change the settings of the server, to turn it off or to pair \
         devices.",
    );
    let mut status = ServerStatus {
        enabled: true,
        ..ServerStatus::default()
    };
    let only_here = text("On. Only this Mac can reach the server now.");
    assert_eq!(
        server_row(Some(&status)),
        (only_here.to_owned(), false, note)
    );

    status.listen = ListenAddress::Network("192.168.1.20".into());
    status.network_paused = true;
    let paused = text(
        "On, but sharing is paused: this Mac is on a network that you did not share on. Other \
         devices on this network cannot reach it.",
    );
    assert_eq!(server_row(Some(&status)), (paused.to_owned(), false, note));

    let error = "Readwyn server cannot use the port 7313.";
    status.listen_error = Some(error.into());
    assert_eq!(server_row(Some(&status)), (error.to_owned(), true, note));
}

#[test]
fn the_server_group_holds_the_network_and_the_icon_while_the_server_is_on() {
    let state = SettingsState {
        server: Some(ServerStatus {
            enabled: true,
            running: true,
            listen: ListenAddress::AllNetworks,
            listen_error: Some("The port 7313 is in use.".into()),
            ..ServerStatus::default()
        }),
        ..SettingsState::default()
    };
    let parts = state.server_parts();
    assert!(parts.status && !parts.off_note);
    assert!(parts.network && parts.tray_icon);
    assert!(parts.warning.is_some(), "{parts:?}");
    assert_eq!(
        parts.listen_error.as_deref(),
        Some("The port 7313 is in use.")
    );
}

#[test]
fn sharing_paused_shows_the_note_and_the_button_in_place_of_the_warning() {
    let mut state = SettingsState {
        server: Some(ServerStatus {
            enabled: true,
            running: true,
            listen: ListenAddress::Network("192.168.1.20".into()),
            port: 7313,
            network_paused: true,
            ..ServerStatus::default()
        }),
        ..SettingsState::default()
    };
    let parts = state.server_parts();
    assert!(parts.paused && parts.status && parts.network, "{parts:?}");
    assert_eq!(parts.warning, None);
    assert_eq!(
        state.share_here_request(),
        Some(ListenRequest {
            address: ListenAddress::Network("192.168.1.20".into()),
            port: 7313,
        })
    );
    state.begin_server_switch(false);
    assert!(!state.server_parts().paused);
}

#[test]
fn the_server_group_keeps_only_the_network_line_while_the_server_is_off() {
    let mut state = SettingsState::default();
    assert_eq!(state.server_parts(), ServerParts::default());
    state.server = Some(ServerStatus {
        listen: ListenAddress::AllNetworks,
        ..ServerStatus::default()
    });
    assert_eq!(
        state.server_parts(),
        ServerParts {
            off_note: true,
            network: true,
            ..ServerParts::default()
        }
    );
}

#[test]
fn the_server_group_shows_the_network_line_while_the_server_starts() {
    let mut state = SettingsState {
        server: Some(ServerStatus {
            listen_error: Some("The port 7313 is in use.".into()),
            ..ServerStatus::default()
        }),
        ..SettingsState::default()
    };
    state.begin_server_switch(true);
    assert_eq!(
        state.server_parts(),
        ServerParts {
            network: true,
            ..ServerParts::default()
        }
    );
    state.server_switch = None;
    state.connection = another(ryn_api::LinkState::Connected);
    assert_eq!(state.server_parts(), ServerParts::default());
}
