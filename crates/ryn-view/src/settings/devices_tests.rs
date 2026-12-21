use ryn_api::{ApiError, PairedMac, ServerStatus};

use super::*;

#[test]
fn a_request_has_the_level_of_its_menu_or_of_a_request() {
    let mut state = SettingsState::default();
    assert_eq!(state.request_level("a"), Level::OF_A_REQUEST);
    state.set_request_level("a".to_owned(), Level::Admin);
    state.set_request_level("a".to_owned(), Level::Guest);
    assert_eq!(state.request_level("a"), Level::Guest);
    assert_eq!(state.request_levels.len(), 1);
    assert_eq!(state.request_level("b"), Level::OF_A_REQUEST);
}

#[test]
fn the_answer_of_a_request_has_the_level_of_its_menu() {
    let mut state = SettingsState::default();
    state.set_request_level("a".to_owned(), Level::Admin);
    let answer = state.request_answer("a".to_owned(), Timestamp(5), true);
    assert_eq!(
        answer,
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
    state.apply_answer(Ok(()));
    assert_eq!(state.message, None);
    state.apply_answer(Err(ApiError::invalid("Another request came.")));
    assert_eq!(state.message.as_deref(), Some("Another request came."));
}

#[test]
fn a_port_field_takes_a_port_only() {
    let mut state = SettingsState::default();
    assert_eq!(state.typed_port(" 7313 "), Some(7313));
    assert_eq!(state.message, None);
    assert_eq!(state.typed_port("seven"), None);
    assert_eq!(
        state.message.as_deref(),
        Some("The port is a number from 1 to 65535.")
    );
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
    let other = Connection {
        target: Target::AnotherMac {
            address: "a:1".to_owned(),
        },
        ..Connection::default()
    };
    assert!(!can_connect(&other, " a:1 "));
    assert!(can_connect(&other, "b:2"));
}

/// Nothing answered at the address (the other device was off): Connect tries the same
/// address again.
#[test]
fn connect_tries_again_an_address_that_did_not_answer() {
    let other = Connection {
        target: Target::AnotherMac {
            address: "a:1".to_owned(),
        },
        state: LinkState::NoAnswer,
        ..Connection::default()
    };
    assert!(can_connect(&other, " a:1 "));
}

#[test]
fn a_pairing_starts_from_the_paired_devices_and_ends_clean() {
    let mut state = SettingsState {
        newly_paired: Some("old".to_owned()),
        ..Default::default()
    };
    state.macs.macs.push(PairedMac {
        id: "m".to_owned(),
        name: "iMac".to_owned(),
        level: Level::Reading,
        connected: false,
        last_connected: None,
        paired_at: Timestamp(1),
    });
    state.begin_pairing(Level::Admin);
    assert_eq!(state.pairing_level, Level::Admin);
    assert_eq!(state.paired_before, ["m"]);
    assert_eq!(state.newly_paired, None);
    state.newly_paired = Some("new".to_owned());
    state.end_pairing();
    assert_eq!(state.pairing, None);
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
fn six_digits_complete_a_pairing_code() {
    assert!(!code_complete("12 34 5"));
    assert!(code_complete("123 456"));
    assert!(code_complete("1234567"));
    assert!(!code_complete("abcdef"));
}

#[test]
fn the_devices_tab_shows_its_mark_while_a_request_waits_on_this_mac() {
    let mut state = SettingsState::default();
    assert!(!state.devices_waiting());
    state.server = Some(ServerStatus {
        access_requests: 1,
        ..ServerStatus::default()
    });
    assert!(state.devices_waiting());
    state.connection = another(ryn_api::LinkState::Connected);
    assert!(!state.devices_waiting());
    state.connection = another(ryn_api::LinkState::Waiting);
    assert!(state.devices_waiting());
}

/// The parts of the server of this computer ("Readwyn server", "Paired devices", "Reader
/// apps") stay until the app shows the libraries of the other device:
/// also after a failed Connect, while this computer pairs, waits, or was refused
/// (`PairEnter.dc.html`).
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
        format!(
            "Guest now · {}",
            super::super::state::requested_when(Timestamp(9), Timestamp(9))
        )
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
    assert_eq!(
        remote_line(&Connection::this_mac("This Mac")),
        "Connected · "
    );
}

/// The button Disconnect says only the state, not the address again after the card.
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
            // The line says that the option needs no server, not that it works only while
            // the server is off.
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
    assert_eq!(
        state.this_mac_line(),
        Some(super::super::state::this_mac_libraries_line(2))
    );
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
            pending: state.pending.sentence("Sid’s iMac"),
            fault: None,
        }
    );
    assert!(state.pending.sentence("Sid’s iMac").is_some());
    state.connection = another(ryn_api::LinkState::NeedsPairing);
    assert_eq!(
        state.another_device(),
        AnotherDevice::Entry {
            code: true,
            waiting: false,
        }
    );
    state.connection = another(ryn_api::LinkState::Removed);
    assert_eq!(
        state.another_device(),
        AnotherDevice::Entry {
            code: true,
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

/// The row of a request to pair says the name with its words, and Allow says the pairing
/// number with what to check.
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

/// "Your access" says the level by name.
#[test]
fn your_access_says_its_level_and_what_it_allows() {
    assert_eq!(
        your_access_spoken(Level::Reading),
        format!("Your access: Read. {}", Level::Reading.your_access())
    );
}

/// Once the row of the answered request goes, the focus goes to the access button of the
/// paired device, and a live status says the answer once it came back without an error.
#[test]
fn an_answered_request_gives_the_focus_to_its_device_once_its_row_goes() {
    let mut state = SettingsState::default();
    let request = air_request();
    state.macs.requests.push(request.clone());
    state.answer_asked(Answered::pairing(&request, true, Level::Reading));
    state.note_answered_rows();
    assert_eq!(state.answer_focus(), None, "the row shows");
    assert_eq!(state.answer_spoken(), None, "no answer came back yet");
    state.apply_answer(Ok(()));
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

/// A denied request leaves no device: the focus goes to "Pair a device…".
#[test]
fn a_denied_request_gives_the_focus_to_pair_a_device() {
    let mut state = SettingsState::default();
    let request = air_request();
    state.answer_asked(Answered::pairing(&request, false, Level::Reading));
    state.apply_answer(Ok(()));
    state.note_answered_rows();
    assert_eq!(state.answer_focus(), Some(AnswerFocus::PairButton));
    assert_eq!(
        state.answer_spoken().as_deref(),
        Some("Sid’s MacBook Air is not paired.")
    );
}

/// A refused answer shows its message and says no answer.
#[test]
fn a_refused_answer_says_no_answer() {
    let mut state = SettingsState::default();
    state.answer_asked(Answered::pairing(&air_request(), true, Level::Reading));
    state.apply_answer(Err(ApiError::invalid("Another request came.")));
    assert_eq!(state.answer_spoken(), None);
}

/// The answers of an access request say the level that the device has after them.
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

/// The switch "Readwyn server" moves at the click and says "Starting…" until the status
/// of the server shows the new setting. It did show "Off" until the call returned.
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
    // A status of the server from before the call keeps the change.
    state.apply_server_switch(Ok(()));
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
    state.apply_server_switch(Err(ApiError::invalid("The server cannot start.")));
    assert!(!state.server_switch_on());
    assert_eq!(state.server_switch_line(), None);
    assert_eq!(state.message.as_deref(), Some("The server cannot start."));
}

/// A fault of this Mac that stopped the changes kept offline shows as the line of its
/// message under the card of a connected Mac (`SettingsRemoteFlushStopped.dc.html`). While
/// the Mac cannot be reached, the card's own line says why: no second line.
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

/// M42: while the app shows the libraries of another device, the setting Readwyn server
/// keeps its state (`docs/engine/server.md`). A server that was on still shares the libraries of
/// this Mac, and the row says so (`SettingsRemoteServerOn.dc.html`).
#[test]
fn the_server_row_of_another_device_says_what_the_server_of_this_mac_does() {
    let text = ryn_api::system::text;
    let off = (
        text("Off while this Mac shows another device’s libraries."),
        text(
            "The server shares the libraries of this Mac. Choose This Mac above to turn it on \
             and pair devices.",
        ),
    );
    assert_eq!(server_while_remote(None), off);
    let mut status = ServerStatus::default();
    assert_eq!(server_while_remote(Some(&status)), off);

    status.enabled = true;
    assert_eq!(
        server_while_remote(Some(&status)),
        (
            text("On. Other devices can still open the libraries of this Mac."),
            text(
                "The server shares the libraries of this Mac. Choose This Mac above to turn it \
                 off or to pair devices.",
            ),
        )
    );
}

/// The group "Readwyn server" holds the line "Network", its warning, and the checkbox of
/// the icon while the server is on (`SettingsMacs.dc.html`): the tab has four groups.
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

/// On a network that the user did not share on, the note "Sharing is paused" and its
/// button take the place of the warning (`SettingsMacsPaused.dc.html`). The button sends
/// the address and the port of now again.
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
    // While the switch changes, the note waits.
    state.begin_server_switch(false);
    assert!(!state.server_parts().paused);
}

/// While the server is off, the group keeps the line "Network", without the warning and
/// the checkbox of the icon (`SettingsMacsOff.dc.html`). Before the status loads, the
/// group has none of its parts.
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

/// While the switch changes, the group shows the switch line and the line "Network" only
/// (`SettingsMacsStarting.dc.html`). While the window shows the libraries of another
/// device, the group has none of these parts (`SettingsRemoteServerOn.dc.html`).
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
