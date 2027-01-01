use ryn_api::{
    AccessRequest, ApiError, ApiResult, ConnectedMacs, Connection, Level, LibraryId, LibraryInfo,
    LinkState, PartialBackend, ReadingStatus, ServerStatus, ShowRequest, StatusFilter, Target,
    Timestamp,
};

use super::*;
use crate::state::ViewState;

fn another_mac(state: LinkState) -> Connection {
    Connection {
        target: Target::AnotherMac {
            address: "host:1".to_owned(),
        },
        state,
        ..Connection::this_mac("Other")
    }
}

fn show(id: u64, at: i64) -> ShowRequest {
    ShowRequest {
        id,
        url: "readwyn://server".to_owned(),
        more: Vec::new(),
        at: Timestamp(at),
    }
}

#[test]
fn a_new_connection_gives_the_one_before_and_tells_if_the_server_is_another() {
    let mut server = ServerState::default();
    let before = server.connection.clone();
    let new = another_mac(LinkState::Connected);
    let change = server.apply_connection_change(new.clone());
    assert_eq!(
        change,
        Some(ConnectionChange {
            before,
            other_server: true,
            load_libraries: true,
        })
    );
    assert_eq!(server.connection, new);

    let mut same_server = ServerState {
        connection: another_mac(LinkState::Connected),
        ..ServerState::default()
    };
    let with_message = Connection {
        message: Some("Late".to_owned()),
        ..another_mac(LinkState::Connected)
    };
    let change = same_server
        .apply_connection_change(with_message)
        .expect("the message changed");
    assert!(!change.other_server && !change.load_libraries);
}

#[test]
fn the_same_server_that_comes_back_loads_the_libraries_and_is_no_other_server() {
    let mut server = ServerState {
        connection: another_mac(LinkState::Connected),
        connection_seen: true,
        ..ServerState::default()
    };
    let away = server.apply_new_connection(another_mac(LinkState::Unreachable));
    let back = server.apply_new_connection(another_mac(LinkState::Connected));
    let follow_up = |load_libraries| {
        Some(ConnectionFollowUp {
            other_server: false,
            load_libraries,
            load_list: !load_libraries,
            open_pairing: false,
        })
    };
    assert_eq!((away, back), (follow_up(false), follow_up(true)));
}

#[test]
fn pairing_opens_at_launch_and_when_the_other_mac_stops_letting_this_device_in() {
    let server = ServerState {
        connection: another_mac(LinkState::NeedsPairing),
        ..ServerState::default()
    };
    let this_mac = Connection::this_mac("Mac");
    let connected = another_mac(LinkState::Connected);
    assert!(server.must_open_pairing(&this_mac, false));
    assert!(server.must_open_pairing(&connected, true));
    assert!(!server.must_open_pairing(&this_mac, true));

    let no_pairing = ServerState::default();
    assert!(!no_pairing.must_open_pairing(&connected, false));
}

#[test]
fn the_level_of_an_answer_is_the_level_that_the_owner_chose() {
    let mut server = ServerState::default();
    server.request_levels.push(("a".to_owned(), Level::Admin));
    let at = Timestamp(5);
    assert_eq!(
        server.pair_answer("a".to_owned(), at, true),
        PairAnswer {
            id: "a".to_owned(),
            at,
            allow: true,
            level: Level::Admin,
        }
    );
    assert_eq!(
        server.pair_answer("b".to_owned(), at, false).level,
        Level::OF_A_REQUEST
    );
}

#[test]
fn a_check_changes_the_status_and_the_macs_only_if_they_differ() {
    let mut server = ServerState::default();
    assert!(!server.apply_polled_status(None));
    let status = ServerStatus {
        requests: 1,
        ..ServerStatus::default()
    };
    assert!(server.apply_polled_status(Some(status.clone())));
    assert!(!server.apply_polled_status(Some(status)));

    assert!(!server.apply_polled_macs(ConnectedMacs::default()));
    let macs = ConnectedMacs {
        codes_closed: true,
        ..ConnectedMacs::default()
    };
    assert!(server.apply_polled_macs(macs.clone()));
    assert_eq!(server.macs, macs);
}

#[test]
fn a_load_of_the_server_shows_its_status_and_macs_and_leaves_the_connection_to_the_window() {
    let mut server = ServerState::default();
    let connection = another_mac(LinkState::Connected);
    let status = ServerStatus {
        requests: 1,
        ..ServerStatus::default()
    };
    let macs = ConnectedMacs {
        codes_closed: true,
        ..ConnectedMacs::default()
    };
    let back = server.apply_load(ServerLoad {
        status: Some(status.clone()),
        macs: macs.clone(),
        connection: connection.clone(),
    });
    assert_eq!(back, connection);
    assert_eq!(server.status, Some(status));
    assert_eq!(server.macs, macs);
    assert_ne!(server.connection, connection);
}

struct Version(u64);

impl PartialBackend for Version {
    fn version(&self, _library: Option<&LibraryId>) -> ApiResult<u64> {
        Ok(self.0)
    }
}

#[test]
fn a_check_asks_for_the_version_of_the_library_only_if_its_server_can_be_reached() {
    let library = LibraryId("main".into());
    let version = |link| {
        let mut state = ViewState::default();
        state.library.current = Some(library.clone());
        state.server.connection = another_mac(link);
        actions::poll_server(&Version(7), state.poll_request(1, 2)).version
    };
    assert_eq!(version(LinkState::Unreachable), None);
    assert_eq!(
        version(LinkState::Connected),
        Some((Some(library.clone()), 7))
    );
}

#[test]
fn try_again_tells_only_about_a_mac_that_cannot_be_reached() {
    let mut state = ViewState::default();
    let tried = |link| TriedAgain {
        connection: another_mac(link),
        pending: None,
    };
    state.apply_try_again(tried(LinkState::Connected));
    assert_eq!(state.notices.message, None);
    state.apply_try_again(tried(LinkState::Unreachable));
    assert_eq!(
        state.notices.message.as_deref(),
        Some("Can’t reach Other. Check that Other is on, then try again.")
    );
    assert!(state.notices.is_error);
}

#[test]
fn a_refused_answer_is_an_error_and_the_access_requests_still_change() {
    let mut state = ViewState::default();
    state.apply_pair_answer(Ok(()));
    assert_eq!(state.notices.message, None);
    state.apply_pair_answer(Err(ApiError::invalid("Another request")));
    let said = "The request was not answered. Another request";
    assert_eq!(state.notices.message.as_deref(), Some(said));

    let mut state = ViewState::default();
    let macs = ConnectedMacs {
        codes_closed: true,
        ..ConnectedMacs::default()
    };
    state.apply_access_answer(AccessAnswered {
        answer: Err(ApiError::invalid("Replaced")),
        macs: macs.clone(),
    });
    let said = "The request was not answered. Replaced";
    assert_eq!(state.notices.message.as_deref(), Some(said));
    assert_eq!(state.server.macs, macs);
}

fn takes(seen: &mut Option<u64>, shows: &[(u64, i64)]) -> Vec<u64> {
    let mut shows: Vec<ShowRequest> = shows.iter().map(|&(id, at)| show(id, at)).collect();
    let status = ServerStatus {
        show: shows.pop(),
        earlier_shows: shows,
        ..ServerStatus::default()
    };
    let taken = takes_shows(seen, &status, Timestamp(20_000));
    taken.iter().map(|show| show.id).collect()
}

#[test]
fn the_first_status_opens_only_the_pages_of_the_last_ten_seconds() {
    let mut seen = None;
    assert_eq!(takes(&mut seen, &[(3, 10_000)]), [3]);
    assert_eq!(seen, Some(3));

    let mut seen = None;
    assert_eq!(takes(&mut seen, &[(4, 9_999)]), []);
    assert_eq!(seen, Some(4));

    let mut seen = None;
    assert_eq!(
        takes(&mut seen, &[(3, 9_999), (4, 10_000), (5, 10_001)]),
        [4, 5]
    );
    assert_eq!(seen, Some(5));

    let mut seen = None;
    assert_eq!(takes(&mut seen, &[]), []);
    assert_eq!(seen, Some(0));
}

#[test]
fn a_later_status_opens_each_page_with_a_new_id_once() {
    let mut seen = Some(3);
    assert_eq!(takes(&mut seen, &[(3, 0)]), []);
    assert_eq!(takes(&mut seen, &[(2, 0), (3, 0), (4, 0), (5, 0)]), [4, 5]);
    assert_eq!(seen, Some(5));
    assert_eq!(takes(&mut seen, &[(4, 0), (5, 0)]), []);

    assert_eq!(takes(&mut seen, &[]), []);
    assert_eq!(seen, Some(0));
}

#[test]
fn each_page_of_a_server_that_started_again_opens() {
    let mut seen = Some(7);
    assert_eq!(takes(&mut seen, &[(1, 0), (2, 0)]), [1, 2]);
    assert_eq!(seen, Some(2));
}

#[test]
fn a_new_version_reloads_only_for_the_current_library_and_if_nothing_waits() {
    let mut state = ViewState::default();
    let main = LibraryId("main".into());
    let other = LibraryId("other".into());
    state.library.current = Some(main.clone());
    let version = (Some(main.clone()), 2);
    let old = (Some(main.clone()), 1);
    let of_other = (Some(other.clone()), 1);

    assert_eq!(
        state.version_step(Some(&old), &(Some(other), 2), false),
        VersionStep::Ignore
    );
    assert_eq!(
        state.version_step(None, &version, false),
        VersionStep::Remember
    );
    assert_eq!(
        state.version_step(Some(&version), &version, false),
        VersionStep::Ignore
    );
    assert_eq!(
        state.version_step(Some(&of_other), &version, false),
        VersionStep::Remember
    );
    assert_eq!(
        state.version_step(Some(&old), &version, true),
        VersionStep::Ignore
    );
    assert_eq!(
        state.version_step(Some(&old), &version, false),
        VersionStep::Reload { load_detail: None }
    );
    state.book.selected = Some(ryn_api::BookId(3));
    assert_eq!(
        state.version_step(Some(&old), &version, false),
        VersionStep::Reload { load_detail: None }
    );
    state.screen = crate::state::Screen::Book;
    assert_eq!(
        state.version_step(Some(&old), &version, false),
        VersionStep::Reload {
            load_detail: Some(ryn_api::BookId(3))
        }
    );
}

#[test]
fn a_change_of_the_libraries_forgets_the_counts_of_books() {
    let mut state = ViewState::default();
    state
        .library
        .library_books
        .insert(LibraryId("main".into()), 3);
    state.apply_libraries_changed();
    assert!(state.library.library_books.is_empty());
}

#[test]
fn the_requests_to_pair_show_only_on_this_device() {
    let mut server = ServerState::default();
    assert!(!server.shows_requests());
    server.macs.requests.push(ryn_api::PairRequest {
        id: "r1".into(),
        name: "Sid's MacBook Air".into(),
        address: "192.168.1.21".into(),
        number: "418203".into(),
        at: Timestamp(0),
    });
    assert!(server.shows_requests());
    server.connection = another_mac(LinkState::Connected);
    assert!(!server.shows_requests());
}

#[test]
fn the_ask_button_waits_for_the_other_device_and_needs_a_connection() {
    let guest = ServerState {
        connection: Connection {
            level: Some(Level::Guest),
            ..another_mac(LinkState::Connected)
        },
        ..ServerState::default()
    };
    assert_eq!(
        guest.ask_button("Other", true),
        Some(AskButton {
            label: "Ask for Read access…".into(),
            disabled: false,
        })
    );
    assert_eq!(
        guest.ask_button("Other", false),
        Some(AskButton {
            label: "Ask for Read access…".into(),
            disabled: true,
        })
    );
    let waiting = ServerState {
        connection: Connection {
            asked_for: Some(Level::Reading),
            ..guest.connection.clone()
        },
        ..ServerState::default()
    };
    assert_eq!(
        waiting.ask_button("Other", true),
        Some(AskButton {
            label: "Waiting for Other…".into(),
            disabled: true,
        })
    );
    let admin = ServerState {
        connection: Connection {
            level: Some(Level::Admin),
            ..another_mac(LinkState::Connected)
        },
        ..ServerState::default()
    };
    assert_eq!(admin.ask_button("Other", true), None);
}

#[test]
fn a_book_that_is_not_offline_is_named_by_its_title_or_as_this_book() {
    assert_eq!(
        not_available_offline(Some("Middlemarch")),
        "Middlemarch is not available offline. It opens when its library is back."
    );
    assert_eq!(
        not_available_offline(None),
        "This book is not available offline. It opens when its library is back."
    );
    let mut state = ViewState::default();
    state.note_book_away(ryn_api::BookId(9));
    assert_eq!(
        state.notices.message.as_deref(),
        Some("This book is not available offline. It opens when its library is back.")
    );
    assert!(!state.notices.is_error);
}

#[test]
fn a_new_connection_opens_pairing_by_the_connection_seen_before_and_is_then_seen() {
    let mut server = ServerState::default();
    let same = server.connection.clone();
    assert_eq!(server.apply_new_connection(same), None);
    assert!(!server.connection_seen, "the same connection is not seen");
    let follow_up = server.apply_new_connection(another_mac(LinkState::NeedsPairing));
    assert_eq!(
        follow_up,
        Some(ConnectionFollowUp {
            other_server: true,
            load_libraries: true,
            load_list: false,
            open_pairing: true,
        })
    );
    assert!(server.connection_seen);
    let follow_up = server.apply_new_connection(Connection::this_mac("Mac"));
    assert_eq!(
        follow_up,
        Some(ConnectionFollowUp {
            other_server: true,
            load_libraries: true,
            load_list: false,
            open_pairing: false,
        })
    );
}

fn poll(version: Option<SeenVersion>) -> ServerPoll {
    ServerPoll {
        connection: None,
        status: None,
        macs: None,
        version,
        gone: None,
        refused: Vec::new(),
        refused_notes: None,
        dictionaries: None,
        pending: None,
    }
}

#[test]
fn a_connection_that_reads_again_loads_the_libraries() {
    let mut state = ViewState::default();
    let started = Timestamp(0);
    state.apply_connection_unread("The store is locked.".into());

    let locked = state.apply_poll(poll(None), false, started);
    assert_eq!(locked.version, VersionStep::Ignore);

    let reads = ServerPoll {
        connection: Some(state.server.connection.clone()),
        ..poll(None)
    };
    let open = state.apply_poll(reads, false, started);
    assert_eq!(open.version, VersionStep::Reload { load_detail: None });
}

#[test]
fn a_connection_that_reads_again_leaves_a_refused_change_with_the_same_reason() {
    let why = "The disk is full.";
    let mut state = ViewState::default();
    state.apply_connection_unread(why.into());
    for of_the_connection in [
        ryn_text::text!("server-not-loaded", reason = why),
        ryn_text::text!("server-not-connected", reason = why),
        ryn_text::text!("library-libraries-not-loaded", reason = why),
        ryn_text::text!("library-list-not-updated", reason = why),
    ] {
        state.notices.error(of_the_connection);
    }
    let refused = "The setting was not saved. The disk is full.";
    state.notices.error(refused);
    assert!(state.connection_reads_again());
    assert_eq!(state.notices.message.as_deref(), Some(refused));
}

#[test]
fn a_connection_that_reads_again_ends_the_error_of_the_failed_tries() {
    let why = "The store is locked.";
    let mut state = ViewState::default();
    state.apply_connection_unread(why.into());
    let connection = state.server.connection.clone();

    let of_the_list = |reason: &str| ryn_text::text!("library-list-not-updated", reason = reason);
    let refused = Err(ryn_api::ApiError::other(why));
    state.finish_call::<()>(None::<&str>, of_the_list, refused);
    let shown = state.notices.message.as_deref();
    assert_eq!(shown, Some(of_the_list(why).as_str()));
    assert!(state.connection_reads_again());
    assert_eq!(state.notices.message, None, "before the libraries load");
    state.apply_connection(connection.clone());
    assert!(!state.connection_reads_again());

    state.apply_connection_unread(why.into());
    state.notices.error("The device is full.");
    state.apply_connection(connection);
    assert_eq!(
        state.notices.message.as_deref(),
        Some("The device is full.")
    );
}

#[test]
fn a_check_keeps_the_version_and_reloads_only_if_nothing_waits() {
    let mut state = ViewState::default();
    let main = LibraryId("main".into());
    state.library.current = Some(main.clone());
    let started = Timestamp(0);

    let first = state.apply_poll(poll(Some((Some(main.clone()), 1))), false, started);
    assert_eq!(first.version, VersionStep::Remember);
    assert_eq!(state.server.seen_version, Some((Some(main.clone()), 1)));

    let open = state.apply_poll(poll(Some((Some(main.clone()), 2))), true, started);
    assert_eq!(open.version, VersionStep::Ignore, "a reader is open");
    state.notices.pending = 1;
    let busy = state.apply_poll(poll(Some((Some(main.clone()), 2))), false, started);
    assert_eq!(busy.version, VersionStep::Ignore, "a call runs");
    assert_eq!(state.server.seen_version, Some((Some(main.clone()), 1)));

    state.notices.pending = 0;
    let reload = state.apply_poll(poll(Some((Some(main.clone()), 2))), false, started);
    assert_eq!(reload.version, VersionStep::Reload { load_detail: None });
    assert_eq!(state.server.seen_version, Some((Some(main), 2)));

    let none = state.apply_poll(poll(None), false, started);
    assert_eq!(
        none,
        PollFollowUp {
            version: VersionStep::Ignore,
            connection: None,
            shows: Vec::new(),
            load_words: false,
            redraw: false,
        }
    );
}

#[test]
fn the_status_tab_leaves_the_list_while_the_other_mac_is_away_and_comes_back_with_it() {
    let mut state = ViewState::default();
    state.server.connection = another_mac(LinkState::Connected);
    let reading = Some(StatusFilter::Is(ReadingStatus::CurrentlyReading));
    state.library.set_status_tab(reading);
    assert_eq!(state.list_query().filter.status, reading);

    let away = state.apply_poll(
        ServerPoll {
            connection: Some(another_mac(LinkState::Unreachable)),
            ..poll(None)
        },
        false,
        Timestamp(0),
    );
    assert!(away.connection.is_some_and(|follow_up| follow_up.load_list));
    assert_eq!(state.list_query().filter.status, None);

    state.apply_poll(
        ServerPoll {
            connection: Some(another_mac(LinkState::Connected)),
            ..poll(None)
        },
        false,
        Timestamp(0),
    );
    assert_eq!(state.list_query().filter.status, reading);
}

#[test]
fn a_check_takes_the_connection_the_page_to_show_the_status_and_the_macs() {
    let mut state = ViewState::default();
    let started = Timestamp(20_000);
    let page = show(3, 15_000);
    let status = ServerStatus {
        show: Some(page.clone()),
        ..ServerStatus::default()
    };
    let follow_up = state.apply_poll(
        ServerPoll {
            connection: Some(another_mac(LinkState::Connected)),
            status: Some(status.clone()),
            macs: None,
            version: None,
            gone: None,
            refused: Vec::new(),
            refused_notes: None,
            dictionaries: None,
            pending: None,
        },
        false,
        started,
    );
    assert_eq!(
        follow_up,
        PollFollowUp {
            version: VersionStep::Ignore,
            connection: Some(ConnectionFollowUp {
                other_server: true,
                load_libraries: true,
                load_list: false,
                open_pairing: false,
            }),
            shows: vec![page],
            load_words: false,
            redraw: true,
        }
    );
    assert_eq!(state.server.status, Some(status.clone()));
    assert_eq!(state.server.seen_show, Some(3));

    let again = state.apply_poll(
        ServerPoll {
            connection: None,
            status: Some(status),
            macs: None,
            version: None,
            gone: None,
            refused: Vec::new(),
            refused_notes: None,
            dictionaries: None,
            pending: None,
        },
        false,
        started,
    );
    assert_eq!(again.shows, [], "a page opens once");
    assert!(!again.redraw);
}

#[test]
fn a_file_waits_in_the_queue_until_the_libraries_are_loaded() {
    let mut state = ViewState::default();
    let files = vec![
        std::path::PathBuf::from("/b/One.epub"),
        std::path::PathBuf::from("/b/Two.epub"),
    ];
    assert_eq!(state.queued_files(Vec::new()), QueuedFiles::NoFile);
    assert_eq!(
        state.queued_files(files.clone()),
        QueuedFiles::Wait(vec![
            "file:///b/One.epub".to_owned(),
            "file:///b/Two.epub".to_owned()
        ])
    );
    state.set_rows(Vec::new(), ryn_api::Facets::default());
    assert_eq!(state.queued_files(Vec::new()), QueuedFiles::NoFile);
    assert_eq!(state.queued_files(files.clone()), QueuedFiles::Open(files));
}

#[test]
fn a_change_back_to_this_device_is_said() {
    let mut server = ServerState::default();
    let remote = another_mac(LinkState::Connected);
    let here = Connection::this_mac("Mac");
    assert!(!server.leaves_another_device(&remote));
    assert!(!server.leaves_another_device(&here));
    server.apply_new_connection(remote.clone());
    assert!(server.leaves_another_device(&here));
    assert!(!server.leaves_another_device(&remote));
}

#[test]
fn an_ask_button_that_is_off_asks_nothing() {
    use LinkState::{Connected, Unreachable};
    for (level, link, asked_for, asks) in [
        (Level::Guest, Connected, None, Some(Level::Reading)),
        (Level::Guest, Connected, Some(Level::Reading), None),
        (Level::Guest, Unreachable, None, None),
        (Level::Reading, Connected, None, Some(Level::Admin)),
        (Level::Admin, Connected, None, None),
    ] {
        let server = ServerState {
            connection: Connection {
                level: Some(level),
                asked_for,
                ..another_mac(link.clone())
            },
            ..ServerState::default()
        };
        assert_eq!(
            server.ask_for_next_level_request(),
            asks,
            "{level:?}, {link:?}, asked for {asked_for:?}"
        );
    }
}

struct AskedForAccess(ConnectedMacs);

struct NoStatus(AskedForAccess);

impl PartialBackend for NoStatus {
    fn server_status(&self) -> ApiResult<ServerStatus> {
        Err(ApiError::new(ryn_api::ErrorKind::Other, "busy"))
    }

    fn connected_macs(&self) -> ApiResult<ConnectedMacs> {
        self.0.connected_macs()
    }
}

impl PartialBackend for AskedForAccess {
    fn server_status(&self) -> ApiResult<ServerStatus> {
        Ok(ServerStatus {
            access_requests: self.0.access_requests.len() as u32,
            ..ServerStatus::default()
        })
    }

    fn connected_macs(&self) -> ApiResult<ConnectedMacs> {
        Ok(self.0.clone())
    }
}

#[test]
fn the_card_of_an_access_request_shows_at_each_check_until_an_answer() {
    let asked = ConnectedMacs {
        access_requests: vec![AccessRequest {
            id: "tablet".into(),
            name: "Tablet".into(),
            current: Level::Guest,
            level: Level::Reading,
            at: Timestamp(5),
        }],
        ..ConnectedMacs::default()
    };
    let backend = AskedForAccess(asked.clone());
    let mut state = ViewState::default();
    for tick in 1..=3 {
        let found = actions::poll_server(&backend, state.poll_request(tick, 2));
        let follow_up = state.apply_poll(found, false, Timestamp(0));
        assert_eq!(state.server.macs, asked, "check {tick}");
        assert_eq!(follow_up.redraw, tick == 1, "check {tick}");
    }
    let no_status = NoStatus(backend);
    for tick in 4..=5 {
        let found = actions::poll_server(&no_status, state.poll_request(tick, 2));
        state.apply_poll(found, false, Timestamp(0));
        assert_eq!(state.server.macs, asked, "check {tick}, without a status");
    }
    let answered = AskedForAccess(ConnectedMacs::default());
    let found = actions::poll_server(&answered, state.poll_request(6, 2));
    state.apply_poll(found, false, Timestamp(0));
    assert_eq!(state.server.macs, ConnectedMacs::default(), "the answer");
}

#[test]
fn a_held_change_stops_the_check_that_can_switch_to_the_server_that_accepts() {
    let mut state = ViewState::default();
    state.server.connection = another_mac(LinkState::Waiting);
    assert!(state.poll_request(1, 2).check);
    let (held, _) = state.notices.held.hold("Removed Emma.".to_owned());
    assert!(
        !state.poll_request(1, 2).check,
        "the change goes to the other"
    );
    state.server.connection = another_mac(LinkState::Connected);
    assert!(state.poll_request(15, 2).check, "no switch waits");
    assert!(!state.poll_request(1, 2).check, "a check at each tick");
    state.server.connection = another_mac(LinkState::Waiting);
    state.notices.held.release(held);
    assert!(state.poll_request(1, 2).check);
}

struct Deletes {
    libraries: Vec<&'static str>,
    fault: ApiError,
}

impl PartialBackend for Deletes {
    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        Ok(self.libraries.iter().copied().map(library_named).collect())
    }

    fn version(&self, _library: Option<&LibraryId>) -> ApiResult<u64> {
        Err(self.fault.clone())
    }
}

fn library_named(id: &str) -> LibraryInfo {
    LibraryInfo {
        id: LibraryId(id.into()),
        name: id.to_owned(),
        data_folder: Default::default(),
    }
}

fn check_of_kids(backend: &Deletes, open: bool) -> VersionStep {
    let mut state = ViewState::default();
    let kids = Some(LibraryId("kids".into()));
    state.library.current = kids.clone();
    state.server.seen_version = Some((kids, 1));
    let found = actions::poll_server(backend, state.poll_request(1, 2));
    state.apply_poll(found, open, Timestamp(0)).version
}

#[test]
fn a_check_loads_the_libraries_again_if_another_device_deleted_the_shown_one() {
    let mut backend = Deletes {
        libraries: vec!["main"],
        fault: ApiError::not_found("no library kids"),
    };
    assert_eq!(check_of_kids(&backend, true), VersionStep::Ignore);
    assert_eq!(
        check_of_kids(&backend, false),
        VersionStep::Reload { load_detail: None }
    );
    backend.libraries.push("kids");
    assert_eq!(check_of_kids(&backend, false), VersionStep::Ignore);
}

fn guest(sees: ryn_api::GuestSees) -> Connection {
    Connection {
        level: Some(Level::Guest),
        guest_sees: sees,
        ..another_mac(LinkState::Connected)
    }
}

#[test]
fn a_guest_sorts_and_filters_only_by_the_values_that_the_host_shows() {
    use ryn_api::{GuestSees, ReadingStatus, SortKey, StatusFilter};
    let mut state = ViewState::default();
    state.library.query.sort = SortKey::PercentRead;
    state.library.query.filter.status = Some(StatusFilter::Is(ReadingStatus::Read));

    let follow_up = state.apply_new_connection(guest(GuestSees::default()));
    assert!(follow_up.unwrap().load_list);
    assert_eq!(state.library.query.filter.status, None);
    assert_eq!(state.list_query().sort, SortKey::DateAdded);
    let keys: Vec<SortKey> = state.sort_keys().collect();
    assert_eq!(keys.len(), 3, "{keys:?}");

    let follow_up = state.apply_new_connection(guest(GuestSees::ALL));
    assert!(follow_up.unwrap().load_list, "the list has the values now");
    assert_eq!(state.list_query().sort, SortKey::PercentRead);
    assert_eq!(state.sort_keys().count(), SortKey::ALL.len());
}

#[test]
fn the_notebook_of_a_guest_shows_my_words() {
    use crate::state::NotebookView;
    let mut state = ViewState::default();
    assert_eq!(state.notebook_view(), NotebookView::Highlights);
    state.server.connection = guest(ryn_api::GuestSees::ALL);
    assert_eq!(state.notebook_view(), NotebookView::Words);
}
