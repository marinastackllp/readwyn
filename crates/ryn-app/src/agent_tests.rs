use super::*;
use ryn_api::ServerStatus;

#[test]
fn a_sandboxed_server_gives_the_app_its_urls_through_the_status() {
    let urls = ["file:///tmp/a.epub".to_owned()];
    assert_eq!(start_arguments(&urls, false), urls);
    assert!(start_arguments(&urls, true).is_empty());
}

#[test]
fn the_menu_has_the_status_and_the_actions_of_the_design() {
    let status = ServerStatus {
        enabled: true,
        running: true,
        connected_macs: 2,
        requests: 1,
        ..ServerStatus::default()
    };
    assert_eq!(
        menu_entries(&status),
        [
            MenuEntry::Status("Readwyn server is running".into()),
            MenuEntry::Line("2 devices connected · 1 asks to connect".into()),
            MenuEntry::Separator,
            MenuEntry::Action("Open Readwyn", MenuAction::OpenApp),
            MenuEntry::Action("Pair a device…", MenuAction::PairDevice),
            MenuEntry::Action("Connected devices…", MenuAction::ConnectedDevices),
            MenuEntry::Separator,
            MenuEntry::Action("Turn off Readwyn server", MenuAction::TurnOff),
            MenuEntry::Action("Don’t show this icon", MenuAction::HideIcon),
        ]
    );
    #[cfg(target_os = "macos")]
    assert_eq!(
        right_click_entries(),
        [MenuEntry::Action(
            "Don’t show this icon",
            MenuAction::HideIcon
        )]
    );
}

#[test]
fn the_buttons_of_a_notification_answer_the_request() {
    assert_eq!(answer_of("allow"), Answer::Allow);
    assert_eq!(answer_of("deny"), Answer::Deny);
    assert_eq!(answer_of("default"), Answer::Open);
    assert_eq!(
        answer_of("com.apple.UNNotificationDefaultActionIdentifier"),
        Answer::Open
    );
}

fn pair_request(id: &str, address: &str, at: i64) -> PairRequest {
    PairRequest {
        id: id.into(),
        name: "Sid’s MacBook Air".into(),
        address: address.into(),
        number: "418203".into(),
        at: ryn_api::Timestamp(at),
    }
}

fn access_request(id: &str, level: Level, at: i64) -> AccessRequest {
    AccessRequest {
        id: id.into(),
        name: "Living room iMac".into(),
        current: Level::Guest,
        level,
        at: ryn_api::Timestamp(at),
    }
}

#[test]
fn a_request_that_replaces_another_has_another_key() {
    let first = pair_request("mac-x", "192.168.1.31", 1_000);
    let other = pair_request("mac-x", "192.168.1.66", 1_000);
    assert_ne!(pair_key(&first), pair_key(&other));
    assert_ne!(
        pair_key(&first),
        pair_key(&pair_request("mac-x", "192.168.1.31", 1_001))
    );
    assert_ne!(
        access_key(&access_request("b", Level::Reading, 2_000)),
        access_key(&access_request("b", Level::Admin, 2_000))
    );
    assert!(pair_key(&first).starts_with("pair:"));
    assert!(access_key(&access_request("b", Level::Admin, 2_000)).starts_with("access:"));
}

#[test]
fn a_notification_answers_only_the_request_that_it_showed() {
    let mut macs = ConnectedMacs {
        requests: vec![
            pair_request("a", "192.168.1.31", 1),
            pair_request("b", "192.168.1.32", 2),
        ],
        macs: Vec::new(),
        access_requests: vec![access_request("b", Level::Reading, 3)],
        codes_closed: false,
    };
    let shown_pair = pair_key(&macs.requests[1]);
    let shown_access = access_key(&macs.access_requests[0]);
    assert_eq!(
        shown_request(&macs, RequestKind::Pair, "b", Some(&shown_pair)),
        Target::Pair(ryn_api::Timestamp(2))
    );
    assert_eq!(
        shown_request(&macs, RequestKind::Access, "b", Some(&shown_access)),
        Target::Access(Level::Reading, ryn_api::Timestamp(3))
    );
    assert_eq!(
        shown_request(&macs, RequestKind::Access, "b", Some(&shown_pair)),
        Target::Changed
    );
    assert_eq!(
        shown_request(&macs, RequestKind::Pair, "a", Some(&shown_pair)),
        Target::Changed
    );
    assert_eq!(
        shown_request(&macs, RequestKind::Pair, "b", None),
        Target::Changed
    );
    assert_eq!(
        shown_request(&macs, RequestKind::Access, "a", Some(&shown_access)),
        Target::Gone
    );
    assert_eq!(
        shown_request(&macs, RequestKind::Pair, "c", Some(&shown_pair)),
        Target::Gone
    );

    macs.access_requests = vec![access_request("b", Level::Admin, 3)];
    assert_eq!(
        shown_request(&macs, RequestKind::Access, "b", Some(&shown_access)),
        Target::Changed
    );
    macs.requests[1] = pair_request("b", "192.168.1.32", 4);
    assert_eq!(
        shown_request(&macs, RequestKind::Pair, "b", Some(&shown_pair)),
        Target::Changed
    );
}

fn posted(postings: &[Posting]) -> Vec<(RequestKind, String, String)> {
    postings
        .iter()
        .map(|p| (p.kind, p.id.clone(), p.key.clone()))
        .collect()
}

#[test]
fn the_notified_requests_are_keyed_by_the_kind_and_the_id() {
    let macs = ConnectedMacs {
        requests: vec![pair_request("b", "192.168.1.32", 2)],
        macs: Vec::new(),
        access_requests: vec![access_request("b", Level::Reading, 3)],
        codes_closed: false,
    };
    let (postings, notified) = to_post(&macs, &Notified::new());
    assert_eq!(
        posted(&postings),
        [
            (RequestKind::Pair, "b".into(), pair_key(&macs.requests[0])),
            (
                RequestKind::Access,
                "b".into(),
                access_key(&macs.access_requests[0])
            ),
        ]
    );
    assert_eq!(postings[0].title, "Sid’s MacBook Air asks to connect.");
    assert_eq!(notified.len(), 2);
    let (postings, again) = to_post(&macs, &notified);
    assert!(postings.is_empty());
    assert_eq!(again, notified);

    let mut notified = notified;
    for at in 10..110 {
        let macs = ConnectedMacs {
            requests: vec![pair_request("b", "192.168.1.32", at)],
            macs: Vec::new(),
            access_requests: Vec::new(),
            codes_closed: false,
        };
        let (postings, next) = to_post(&macs, &notified);
        assert_eq!(
            posted(&postings),
            [(RequestKind::Pair, "b".into(), pair_key(&macs.requests[0]))]
        );
        notified = next;
        assert_eq!(notified.len(), 1);
        assert_eq!(
            notified.get(&(RequestKind::Pair, "b".to_owned())),
            Some(&pair_key(&macs.requests[0]))
        );
    }

    let (postings, notified) = to_post(&ConnectedMacs::default(), &notified);
    assert!(postings.is_empty());
    assert!(notified.is_empty());
}

#[test]
fn a_request_posts_the_notification_of_the_design() {
    assert_eq!(
        pair_notification("Sid’s MacBook Air", "418203"),
        (
            "Sid’s MacBook Air asks to connect.".to_owned(),
            "Pairing number 418 203. Allow only if Sid’s MacBook Air shows the same number. It gets the Read level. You can change it in Settings."
                .to_owned()
        )
    );
    assert_eq!(
        access_notification("Living room iMac", Level::Reading),
        (
            "Living room iMac asks for Read access.".to_owned(),
            "Allow gives it the Read level. You can change it in Settings.".to_owned()
        )
    );
    #[cfg(target_os = "macos")]
    assert_eq!(
        hidden_notification(),
        (
            "The menu bar icon is hidden",
            "To show it again, open Settings › Other devices."
        )
    );
}

#[test]
#[cfg(unix)]
fn an_app_that_ended_starts_again_at_the_next_open() {
    assert!(starts_app(false));
    app_ended(Some(Duration::from_secs(60)));
    assert!(!starts_app(false), "one open started the app twice");
    let app = std::process::Command::new("true").spawn();
    wait_for_the_end(app).unwrap().join().unwrap();
    assert!(starts_app(false), "the app ended, and nothing opened");
    app_ended(None);
    assert!(
        starts_app(false),
        "the app without a start time ended, and nothing opened"
    );
    assert!(!starts_app(true));
    let missing = std::process::Command::new("/nonexistent/readwyn").spawn();
    assert!(wait_for_the_end(missing).is_none());
    assert!(
        starts_app(false),
        "the app did not start, and nothing opened"
    );
}

#[cfg(unix)]
fn without_app_folder<T>(server: &Server, root: &Path, act: impl FnOnce() -> T) -> T {
    let folder = server.core().paths().app_support.clone();
    let away = root.join("away");
    std::fs::rename(&folder, &away).unwrap();
    let result = act();
    std::fs::rename(&away, &folder).unwrap();
    result
}

#[test]
#[cfg(unix)]
fn an_answer_that_is_not_stored_opens_the_requests() {
    let root = tempfile::tempdir().unwrap();
    let server = agent_notified_requests_stay_bounded_tests::test_server(root.path());
    agent_notified_requests_stay_bounded_tests::ask_to_pair(&server, "mac-x".into());
    let key = pair_key(&server.connected_macs().requests[0]);
    let allow = || {
        page_after_answer(
            &server,
            RequestKind::Pair,
            "mac-x",
            Some(&key),
            Answer::Allow,
        )
    };

    let page = without_app_folder(&server, root.path(), allow);
    let macs = server.connected_macs();
    assert_eq!((macs.requests.len(), macs.macs.len()), (1, 0));
    assert_eq!(page, Some("readwyn://server"));

    assert_eq!(allow(), None);
    assert_eq!(server.connected_macs().macs.len(), 1);
    assert_eq!(allow(), None, "the request is gone");
}

#[test]
#[cfg(unix)]
fn an_icon_that_stays_is_not_called_hidden() {
    let root = tempfile::tempdir().unwrap();
    let server = agent_notified_requests_stay_bounded_tests::test_server(root.path());
    let after = without_app_folder(&server, root.path(), || hide_icon_of(&server));
    assert!(server.config().menu_bar_icon);
    assert_ne!(after.title, hidden_notification().0);
    assert_eq!(after.body, ryn_api::fault::Fault::FolderGone.message());
    assert_eq!(after.page, "readwyn://server");

    let after = hide_icon_of(&server);
    assert!(!server.config().menu_bar_icon);
    assert_eq!((after.title, after.body.as_str()), hidden_notification());
    assert_eq!(after.page, "readwyn://server/menu-bar");
}

#[test]
#[cfg(unix)]
fn a_turn_off_that_is_not_stored_keeps_the_server_and_says_so() {
    let root = tempfile::tempdir().unwrap();
    let server = agent_notified_requests_stay_bounded_tests::test_server(root.path());
    server.save_enabled(true).unwrap();
    let folder = server.core().paths().app_support.clone();
    let result = without_app_folder(&server, root.path(), || stop_sharing(&server));

    assert!(ServerConfig::read(&folder).unwrap().enabled);
    let error = result.expect_err("the setting is still on, so the turn-off failed");
    assert_eq!(
        not_off_notification(&error),
        (
            "Readwyn server was not turned off",
            format!(
                "It still shares your libraries. {}",
                ryn_api::fault::Fault::FolderGone.message()
            )
        )
    );
    assert!(server.holds_libraries());
    assert!(server.config().enabled);

    stop_sharing(&server).unwrap();
    assert!(!ServerConfig::read(&folder).unwrap().enabled);
    assert!(!server.holds_libraries());
}
