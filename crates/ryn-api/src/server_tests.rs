use super::*;

fn remote(state: LinkState, level: Level) -> Connection {
    Connection {
        target: Target::AnotherMac {
            address: "host:7313".into(),
        },
        state,
        level: Some(level),
        ..Connection::this_mac("A")
    }
}

#[test]
fn an_admin_adds_books_while_the_mac_with_the_libraries_can_be_reached() {
    assert!(Connection::this_mac("A").can_add_books());
    assert!(remote(LinkState::Connected, Level::Admin).can_add_books());
    assert!(!remote(LinkState::Connected, Level::Reading).can_add_books());
    assert!(!remote(LinkState::Unreachable, Level::Admin).can_add_books());
}

#[test]
fn the_server_of_another_mac_converts_its_own_books() {
    assert!(Connection::this_mac("A").converts_books());
    assert!(!remote(LinkState::Connected, Level::Admin).converts_books());
}

#[test]
fn a_mac_must_pair_only_with_another_mac_that_asks_for_it() {
    assert!(remote(LinkState::NeedsPairing, Level::Guest).must_pair());
    assert!(remote(LinkState::Removed, Level::Guest).must_pair());
    assert!(!remote(LinkState::Waiting, Level::Guest).must_pair());
    let this = Connection {
        state: LinkState::Removed,
        ..Connection::this_mac("A")
    };
    assert!(this.pairs_with_code());
    assert!(!this.must_pair());
}

#[test]
fn a_server_that_came_back_is_the_same_server() {
    let this = Connection::this_mac("A");
    let other = remote(LinkState::Connected, Level::Admin);
    assert!(other.is_other_server_than(&this));
    assert!(!other.is_other_server_than(&other));
    let away = remote(LinkState::Unreachable, Level::Admin);
    assert!(!other.is_other_server_than(&away));
    assert!(!away.is_other_server_than(&other));
    assert!(other.is_back_since(&away));
    assert!(!other.is_back_since(&other));
    assert!(!away.is_back_since(&other));
    let removed = remote(LinkState::Removed, Level::Admin);
    assert!(removed.is_other_server_than(&other));
}

#[test]
fn a_guest_reads_privately_and_sees_no_stats() {
    assert!(Level::Guest.reads_privately());
    assert!(!Level::Guest.sees_stats());
    assert!(!Level::Reading.reads_privately());
    assert!(Level::Reading.sees_stats());
}

#[test]
fn a_link_of_the_background_server_names_a_part_of_settings() {
    assert_eq!(
        ServerLink::parse("readwyn://server"),
        Some(ServerLink::Server)
    );
    assert_eq!(
        ServerLink::parse("readwyn://server/"),
        Some(ServerLink::Server)
    );
    assert_eq!(
        ServerLink::parse("readwyn://server/pair"),
        Some(ServerLink::Pair)
    );
    assert_eq!(
        ServerLink::parse("readwyn://server/menu-bar"),
        Some(ServerLink::MenuBar)
    );
    assert_eq!(ServerLink::parse("readwyn://"), None);
    assert_eq!(ServerLink::parse("https://server"), None);
}

#[test]
fn a_request_that_waits_checks_at_each_tick_and_the_rest_every_30_s() {
    let waiting = Connection {
        state: LinkState::Waiting,
        ..Connection::this_mac("A")
    };
    assert!(waiting.checks_at(1, 2));
    let away = Connection {
        state: LinkState::Unreachable,
        ..Connection::this_mac("A")
    };
    assert!(!away.checks_at(1, 2));
    assert!(away.checks_at(15, 2));
    // The libraries of this Mac need no check.
    assert!(!Connection::this_mac("A").checks_at(15, 2));
}

#[test]
fn levels_order_from_guest_to_admin() {
    assert!(Level::Guest < Level::Reading && Level::Reading < Level::Admin);
    assert!(!Level::Guest.can_save());
    assert!(Level::Reading.can_save() && !Level::Reading.is_admin());
    assert!(Level::Admin.is_admin());
    for level in Level::ALL {
        assert_eq!(level.as_str().parse::<Level>().unwrap(), level);
    }
}

#[test]
fn only_this_mac_is_a_closed_listening_address() {
    assert!(!ListenAddress::ThisMac.is_open());
    assert!(ListenAddress::AllNetworks.is_open());
    assert!(ListenAddress::Network("192.168.1.20".into()).is_open());
    assert_eq!(ListenAddress::ThisMac.ip(), "127.0.0.1");
}

#[test]
fn a_pairing_code_shows_in_two_groups() {
    let code = PairingCode {
        code: "482913".into(),
        level: Level::Reading,
        expires: Timestamp(0),
        name: "Mac".into(),
        addresses: Vec::new(),
    };
    assert_eq!(code.grouped(), "482 913");
}

#[test]
fn the_levels_have_the_labels_and_descriptions_of_the_design() {
    assert_eq!(Level::ALL.map(Level::label), ["Guest", "Read", "Admin"]);
    assert_eq!(
        Level::Guest.summary(),
        "Read books. Nothing is saved; every book opens privately."
    );
    assert_eq!(
        Level::Reading.summary(),
        "Also keep progress, highlights, notes and My Words, keep books offline and sync a Kobo."
    );
    assert_eq!(
        Level::Admin.summary(),
        "Everything, also adding and removing books, editing details, libraries and these settings."
    );
    assert_eq!(
        Level::Admin.caution(),
        Some("Only for a device you own. It can delete books and libraries for every device.")
    );
    assert_eq!(Level::Guest.caution(), None);
    assert_eq!(Level::Reading.caution(), None);
    // The stored name stays: `macs.json` and `connection.json` keep "reading".
    assert_eq!(
        serde_json::to_string(&Level::Reading).unwrap(),
        "\"reading\""
    );
}

#[test]
fn a_mac_can_ask_for_the_next_level() {
    assert_eq!(Level::Guest.next(), Some(Level::Reading));
    assert_eq!(Level::Reading.next(), Some(Level::Admin));
    assert_eq!(Level::Admin.next(), None);
    assert_eq!(Level::Reading.access(), "Read access");
    assert_eq!(
        Level::Guest.ask_for_next().as_deref(),
        Some("Ask for Read access…")
    );
    assert_eq!(Level::Admin.ask_for_next(), None);
}

#[test]
fn your_access_says_what_this_mac_can_do_on_the_other_mac() {
    assert_eq!(
        Level::Guest.your_access(),
        "Read every book privately. Nothing is saved."
    );
    assert_eq!(
        Level::Reading.your_access(),
        "Read, keep your place, highlight, keep books offline and sync a Kobo."
    );
    assert_eq!(
        Level::Admin.your_access(),
        "Everything, also adding and removing books, editing details, libraries and the settings of the server."
    );
    assert_eq!(
        Level::Reading.ask_name_for_next("Sid’s iMac").as_deref(),
        Some("Ask Sid’s iMac for Admin access…")
    );
    assert_eq!(Level::Admin.ask_name_for_next("Sid’s iMac"), None);
}

#[test]
fn the_books_kept_offline_show_their_count_and_size() {
    let kept = |books, bytes| OfflineBooks { books, bytes };
    // On Linux: "this computer" (`crate::system`).
    let w = |text: &str| crate::system::words(text).into_owned();
    assert_eq!(
        kept(12, 1_100_000_000).line(),
        w("12 books kept on this Mac · 1.1 GB")
    );
    assert_eq!(
        kept(1, 900_000).line(),
        w("1 book kept on this Mac · 0.9 MB")
    );
    assert_eq!(
        kept(3, 245_000_000).line(),
        w("3 books kept on this Mac · 245 MB")
    );
    assert_eq!(kept(0, 0).line(), w("No books kept on this Mac"));
    assert_eq!(size_label(12_400), "12 KB");
    assert_eq!(size_label(400), "1 KB");
}

/// A size label splits into its value and its unit at a space or at a no-break space:
/// Polish keeps a number with its unit ("40\u{a0}MB").
#[test]
fn a_size_label_splits_into_its_value_and_its_unit() {
    assert_eq!(size_value_and_unit("40 MB"), Some(("40", "MB")));
    assert_eq!(size_value_and_unit("40\u{a0}MB"), Some(("40", "MB")));
    assert_eq!(size_value_and_unit("1.2 GB"), Some(("1.2", "GB")));
    assert_eq!(size_value_and_unit("40MB"), None);
}

#[test]
fn the_connected_devices_are_counted_in_words() {
    assert_eq!(devices_connected(0), "No devices connected");
    assert_eq!(devices_connected(1), "1 device connected");
    assert_eq!(devices_connected(2), "2 devices connected");
}

fn status() -> ServerStatus {
    ServerStatus {
        enabled: true,
        running: true,
        name: "Sid’s iMac".into(),
        port: DEFAULT_PORT,
        networks: vec![
            Network {
                name: "Wi-Fi".into(),
                ip: "192.168.1.20".into(),
            },
            Network {
                name: "Ethernet".into(),
                ip: "10.0.0.5".into(),
            },
        ],
        ..ServerStatus::default()
    }
}

/// The file that a reset can move aside goes over the wire with the status. A status of an
/// earlier server has none, and a file of a newer version that this version does not know
/// reads as none: the rest of the status still reads.
#[test]
fn the_damaged_file_of_the_status_reads_from_earlier_and_newer_servers() {
    let mut damaged = status();
    damaged.damaged = Some(DamagedFile::ServerKey);
    let json = serde_json::to_value(&damaged).unwrap();
    assert_eq!(json["damaged"], "server-key");
    let back: ServerStatus = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(back, damaged);

    let mut earlier = json.clone();
    earlier.as_object_mut().unwrap().remove("damaged");
    let read: ServerStatus = serde_json::from_value(earlier).unwrap();
    assert_eq!(read.damaged, None);
    assert_eq!(read.name, "Sid’s iMac");

    let mut newer = json;
    newer["damaged"] = "server-catalogue".into();
    let read: ServerStatus = serde_json::from_value(newer).unwrap();
    assert_eq!(read.damaged, None);
    assert_eq!(read.name, "Sid’s iMac");

    let none = serde_json::to_value(status()).unwrap();
    assert!(none.get("damaged").is_none(), "{none}");
}

#[test]
fn the_status_line_counts_devices_and_requests() {
    let mut status = status();
    status.connected_macs = 2;
    assert_eq!(status.summary(), "2 devices connected");
    status.requests = 1;
    assert_eq!(status.summary(), "2 devices connected · 1 asks to connect");
    status.requests = 2;
    status.access_requests = 1;
    assert_eq!(
        status.summary(),
        "2 devices connected · 2 ask to connect · 1 asks for more access"
    );
    assert_eq!(status.waiting_requests(), 3);
}

#[test]
fn the_listening_address_shows_the_name_of_its_network() {
    let mut status = status();
    // On Linux: "this computer" (`crate::system`).
    let w = |text: &str| Some(crate::system::words(text).into_owned());
    assert_eq!(Some(status.listen_label()), w("This Mac only"));
    assert_eq!(status.listen_warning(), None);
    status.listen = ListenAddress::Network("192.168.1.20".into());
    assert_eq!(status.listen_label(), "Wi-Fi · 192.168.1.20");
    assert_eq!(
        status.listen_warning(),
        w("Anything on your Wi-Fi can reach this Mac. Only paired devices can open the libraries.")
    );
    status.listen = ListenAddress::AllNetworks;
    assert_eq!(status.listen_label(), "All networks");
    assert_eq!(
        status.listen_warning(),
        w(
            "Anything on your networks can reach this Mac. Only paired devices can open the libraries."
        )
    );
    // An address that is not up now: the address alone.
    status.listen = ListenAddress::Network("172.16.0.9".into());
    assert_eq!(status.listen_label(), "172.16.0.9");
    assert_eq!(
        status.listen_warning(),
        w(
            "Anything on the network of 172.16.0.9 can reach this Mac. Only paired devices can open the libraries."
        )
    );
}

#[test]
fn the_changes_that_wait_read_as_one_sentence() {
    let name = "Sid’s iMac";
    assert_eq!(PendingChanges::default().sentence(name), None);
    let changes = PendingChanges {
        books: 1,
        highlights: 3,
        bookmarks: 0,
        words: 0,
    };
    assert_eq!(
        changes.sentence(name).as_deref(),
        Some("Progress in 1 book and 3 highlights go to Sid’s iMac when it is back.")
    );
    let progress = PendingChanges {
        books: 2,
        ..PendingChanges::default()
    };
    assert_eq!(
        progress.sentence(name).as_deref(),
        Some("Progress in 2 books goes to Sid’s iMac when it is back.")
    );
    let one = PendingChanges {
        highlights: 1,
        ..PendingChanges::default()
    };
    assert_eq!(
        one.sentence(name).as_deref(),
        Some("1 highlight goes to Sid’s iMac when it is back.")
    );
    let all = PendingChanges {
        books: 1,
        highlights: 1,
        bookmarks: 0,
        words: 2,
    };
    assert_eq!(
        all.sentence(name).as_deref(),
        Some("Progress in 1 book, 1 highlight and 2 saved words go to Sid’s iMac when it is back.")
    );
    assert_eq!(all.total(), 4);
}

#[test]
fn the_code_entry_tells_where_the_code_is() {
    let mut connection = Connection {
        state: LinkState::NeedsPairing,
        target: Target::AnotherMac {
            address: "home-nas:7313".into(),
        },
        ..Connection::this_mac("home-nas")
    };
    assert_eq!(connection.pair_title(), "Type the code that home-nas shows");
    assert_eq!(
        connection.pair_hint(),
        (
            "On home-nas: Settings › Other devices › Pair a device…".to_owned(),
            None
        )
    );
    connection.headless = true;
    assert_eq!(connection.pair_title(), "Type the code that home-nas gives");
    assert_eq!(
        connection.pair_hint(),
        ("On home-nas, run".to_owned(), Some("ryn-server code"))
    );
}

#[test]
fn the_pairing_number_and_the_code_show_in_two_groups() {
    assert_eq!(grouped("418203"), "418 203");
    assert_eq!(grouped("41820"), "41820");
    let request = PairRequest {
        id: "b".into(),
        name: "Mac B".into(),
        address: "192.168.1.31".into(),
        number: "007311".into(),
        at: Timestamp(0),
    };
    assert_eq!(request.grouped_number(), "007 311");
}

#[test]
fn both_macs_say_to_allow_only_the_same_number() {
    let request = PairRequest {
        id: "b".into(),
        name: "Sid’s MacBook Air".into(),
        address: "192.168.1.31".into(),
        number: "731054".into(),
        at: Timestamp(0),
    };
    assert_eq!(
        request.same_number(),
        "Allow only if Sid’s MacBook Air shows the same number."
    );
    // The Mac that asks: the number while the request waits (`PairWaiting.dc.html`).
    let mut connection = Connection {
        target: Target::AnotherMac {
            address: "192.168.1.20:7313".into(),
        },
        state: LinkState::Waiting,
        name: "Sid’s iMac".into(),
        pairing_number: Some("731054".into()),
        ..Connection::default()
    };
    assert_eq!(
        connection.waiting_number(),
        Some((
            "731 054".to_owned(),
            "Allow only if Sid’s iMac shows the same number.".to_owned()
        ))
    );
    // Without a number, or in another state, nothing shows.
    connection.pairing_number = None;
    assert_eq!(connection.waiting_number(), None);
    connection.pairing_number = Some("731054".into());
    connection.state = LinkState::Denied;
    assert_eq!(connection.waiting_number(), None);
}

#[test]
fn a_connection_closed_before_it_sent_anything_says_so() {
    let mut connection = Connection {
        target: Target::AnotherMac {
            address: "192.168.1.20:7313".into(),
        },
        state: LinkState::Denied,
        name: "Sid’s iMac".into(),
        message: Some("This is not the Sid’s iMac that this Mac paired with.".into()),
        sent_nothing: true,
        refused_pin: None,
        ..Connection::default()
    };
    assert_eq!(
        connection.message_note(),
        Some("Readwyn closed the connection and sent nothing to it.")
    );
    // A refusal of the other Mac ("… did not allow this Mac.") has no note.
    connection.sent_nothing = false;
    assert_eq!(connection.message_note(), None);
}

#[test]
fn the_pairing_code_says_when_too_many_wrong_codes_closed_it() {
    let mut macs = ConnectedMacs::default();
    assert_eq!(macs.code_message(), None);
    macs.codes_closed = true;
    assert_eq!(
        macs.code_message(),
        Some("Too many wrong codes. Make a new code.")
    );
}

#[test]
fn the_app_shows_another_mac_only_after_the_pairing() {
    let mut connection = Connection {
        target: Target::AnotherMac {
            address: "a:1".into(),
        },
        state: LinkState::NeedsPairing,
        name: "A".into(),
        level: None,
        message: None,
        asked_for: None,
        headless: false,
        pairing_number: None,
        sent_nothing: false,
        refused_pin: None,
    };
    // While this Mac pairs, waits, or is refused, the app shows the libraries of
    // this Mac.
    for state in [
        LinkState::NeedsPairing,
        LinkState::Waiting,
        LinkState::Denied,
        LinkState::Removed,
        LinkState::NoAnswer,
    ] {
        connection.state = state.clone();
        assert!(!connection.shows_another_mac(), "{state:?}");
        assert_eq!(connection.effective_level(), Level::Admin, "{state:?}");
    }
    connection.level = Some(Level::Guest);
    for state in [LinkState::Connected, LinkState::Unreachable] {
        connection.state = state.clone();
        assert!(connection.shows_another_mac(), "{state:?}");
        assert_eq!(connection.effective_level(), Level::Guest, "{state:?}");
    }
    assert!(!Connection::this_mac("B").shows_another_mac());
    assert_eq!(Connection::this_mac("B").effective_level(), Level::Admin);
}

/// A level of a newer version reads as the lowest level, Guest: `macs.json`,
/// `connection.json`, and the protocol never stop on it, and it gives no access that the
/// owner did not give.
#[test]
fn an_unknown_level_reads_as_guest() {
    let read = |json: &str| serde_json::from_str::<Level>(json).unwrap();
    assert_eq!(read(r#""owner""#), Level::Guest);
    assert_eq!(read(r#""guest""#), Level::Guest);
    assert_eq!(read(r#""reading""#), Level::Reading);
    assert_eq!(read(r#""admin""#), Level::Admin);
    for level in Level::ALL {
        assert_eq!(read(&serde_json::to_string(&level).unwrap()), level);
    }
}
