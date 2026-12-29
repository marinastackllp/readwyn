use super::*;

fn apps(port: u16) -> ReaderApps {
    ReaderApps {
        port,
        ..ReaderApps::default()
    }
}

#[test]
fn a_new_port_goes_to_the_field_once() {
    let mut state = ReaderAppsState::default();
    assert_eq!(state.apply_reader_apps(apps(7314)), Some("7314".to_owned()));
    assert_eq!(state.apply_reader_apps(apps(7314)), None);
    assert_eq!(state.apply_reader_apps(apps(8000)), Some("8000".to_owned()));
    assert_eq!(state.apps.as_ref().map(|a| a.port), Some(8000));
}

#[test]
fn only_the_sheet_add_with_a_name_makes_a_request() {
    let mut state = ReaderAppsState::default();
    assert_eq!(state.add_request("Kindle"), None, "no sheet");
    assert!(!state.can_add("Kindle"), "no sheet");
    state.show_add(true);
    assert_eq!(state.add_request("  \t "), None);
    assert!(!state.can_add("  \t "));
    assert_eq!(
        state.add_request("  Kindle  "),
        Some(AddReaderApp {
            name: "Kindle".to_owned(),
            currently_reading: true,
        })
    );
    assert!(state.can_add("  Kindle  "));
    state.apply_added(added(None));
    assert!(!state.can_add("Kindle"), "the sheet of the password");
}

#[test]
fn the_error_of_an_add_goes_with_its_sheet() {
    let mut state = ReaderAppsState::default();
    let error = "A reader app has this name.";
    state.show_add(false);
    assert_eq!(state.apply_add_error(error.to_owned()), None);
    assert_eq!(state.add_error.as_deref(), Some(error));
    state.close_sheet();
    assert_eq!(state.sheet, None);
    assert_eq!(state.add_error, None, "closed");
    assert_eq!(
        state.apply_add_error(error.to_owned()).as_deref(),
        Some(error),
        "without the sheet the window shows the error"
    );

    state.show_add(false);
    state.apply_add_error(error.to_owned());
    state.apply_added(added(None));
    assert_eq!(state.add_error, None, "added");
}

#[test]
fn the_switch_shares_only_while_the_server_is_on() {
    let mut apps = apps(7314);
    apps.sharing = true;
    let off = sharing_switch(&apps);
    assert!(!off.on);
    assert!(!off.enabled);
    assert_eq!(
        off.note,
        "Turn on Readwyn server to share with reader apps."
    );
    apps.server_enabled = true;
    let on = sharing_switch(&apps);
    assert!(on.on);
    assert!(on.enabled);
    assert_eq!(
        on.note,
        ryn_api::system::text(
            "Reader apps such as KOReader, Thorium or Moon+ Reader can browse the libraries of this Mac and download books. They change nothing."
        )
    );
    apps.sharing = false;
    let stopped = sharing_switch(&apps);
    assert!(!stopped.on);
    assert!(stopped.enabled);
}

fn with_names(names: &[&str]) -> ReaderApps {
    ReaderApps {
        names: names.iter().map(|n| (*n).to_owned()).collect(),
        ..ReaderApps::default()
    }
}

#[test]
fn new_names_go_to_the_field_once() {
    let mut state = ReaderAppsState::default();
    state.apply_reader_apps(with_names(&[]));
    assert_eq!(state.names_text(), Some(String::new()));
    assert_eq!(state.names_text(), None);
    state.apply_reader_apps(with_names(&["mac.home", "nas.lan"]));
    assert_eq!(state.names_text(), Some("mac.home, nas.lan".to_owned()));
    state.apply_reader_apps(with_names(&["mac.home", "nas.lan"]));
    assert_eq!(state.names_text(), None);
}

#[test]
fn typed_names_split_at_commas_and_spaces() {
    assert_eq!(
        typed_names(" mac.home,nas.lan  Office.Home ,, "),
        vec!["mac.home", "nas.lan", "Office.Home"]
    );
    assert!(typed_names("  ").is_empty());
}

fn added(address: Option<&str>) -> NewReaderApp {
    NewReaderApp {
        app: ryn_api::ReaderApp {
            id: "boox".into(),
            name: "Boox".into(),
            user: "boox".into(),
            added_at: ryn_api::Timestamp(0),
            last_connected: None,
            currently_reading: false,
        },
        address: address.map(str::to_owned),
        password: "k7mq-2xfp-9rtw-hb3n".into(),
    }
}

fn shared(change: impl FnOnce(&mut ReaderApps)) -> ReaderAppsState {
    let mut apps = ReaderApps {
        sharing: true,
        server_enabled: true,
        listen: ListenAddress::AllNetworks,
        ..apps(7314)
    };
    change(&mut apps);
    ReaderAppsState {
        apps: Some(apps),
        ..ReaderAppsState::default()
    }
}

#[test]
fn a_new_reader_app_without_an_address_says_why() {
    let text = ryn_api::system::text;
    let why = |state: &ReaderAppsState, paused: bool| {
        let server = ServerStatus {
            enabled: true,
            network_paused: paused,
            ..ServerStatus::default()
        };
        state.address_of(&added(None), Some(&server)).unwrap_err()
    };

    let error = "The catalogue cannot use the port 7314.";
    let port_in_use = shared(|apps| apps.listen_error = Some(error.into()));
    assert_eq!(why(&port_in_use, false), error);

    let no_network = "This Mac is not connected to a network. Connect it to get the address.";
    assert_eq!(why(&shared(|_| {}), false), text(no_network));

    let paused = "Sharing is paused: this Mac is on a network that you did not share on. To get \
                  the address, click Done, then “Share on this network”.";
    assert_eq!(why(&shared(|_| {}), true), text(paused));
    let one_network = shared(|apps| apps.listen = ListenAddress::Network("192.168.1.20".into()));
    assert_eq!(why(&one_network, true), text(paused));

    assert_eq!(
        why(&shared(|apps| apps.sharing = false), false),
        "The catalogue is off. Turn on Share with reader apps first."
    );
    assert_eq!(
        why(&shared(|apps| apps.server_enabled = false), false),
        "Turn on Readwyn server to share with reader apps."
    );
}

#[test]
fn a_new_reader_app_shows_the_address_that_the_catalogue_gets_later() {
    let address = "http://192.168.1.20:7314/opds";
    let state = shared(|_| {});
    assert!(state.address_of(&added(None), None).is_err());
    assert_eq!(
        state.address_of(&added(Some(address)), None).as_deref(),
        Ok(address)
    );
    let state = shared(|apps| apps.addresses = vec![address.into()]);
    assert_eq!(state.address_of(&added(None), None).as_deref(), Ok(address));
}
