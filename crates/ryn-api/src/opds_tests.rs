use super::*;

fn apps(listen: ListenAddress) -> ReaderApps {
    ReaderApps {
        sharing: true,
        server_enabled: true,
        listen,
        port: DEFAULT_OPDS_PORT,
        addresses: vec![catalogue_address("192.168.1.20", DEFAULT_OPDS_PORT)],
        ..ReaderApps::default()
    }
}

#[test]
fn the_address_names_the_root_of_the_catalogue() {
    let apps = apps(ListenAddress::Network("192.168.1.20".into()));
    assert_eq!(apps.address(), Some("http://192.168.1.20:7314/opds"));
}

#[test]
fn an_open_catalogue_warns_that_the_password_goes_in_clear() {
    let notice = apps(ListenAddress::AllNetworks).notice().unwrap();
    assert!(notice.is_warning());
    assert!(notice.text(&[]).contains("password in clear"));
    let notice = apps(ListenAddress::ThisMac).notice().unwrap();
    assert_eq!(notice, CatalogueNotice::ThisMacOnly);
    assert!(!notice.is_warning());
}

/// The warning of the catalogue names the network of "Network", as the warning of the
/// server does: "your Ethernet", not always "your Wi-Fi".
#[test]
fn the_warning_names_the_network_of_listen_on() {
    let networks = [
        Network {
            name: "Ethernet".into(),
            ip: "172.16.4.36".into(),
        },
        Network {
            name: "Wi-Fi".into(),
            ip: "192.168.1.20".into(),
        },
    ];
    let text_of = |listen: ListenAddress| apps(listen).notice().unwrap().text(&networks);
    let ethernet = apps(ListenAddress::Network("172.16.4.36".into()))
        .notice()
        .unwrap();
    assert!(ethernet.is_warning());
    let text = text_of(ListenAddress::Network("172.16.4.36".into()));
    assert!(text.starts_with("Anything on your Ethernet can reach the catalogue"));
    assert!(!text.contains("Wi-Fi"));
    let text = text_of(ListenAddress::AllNetworks);
    assert!(text.starts_with("Anything on your networks can reach the catalogue"));
    let text = text_of(ListenAddress::Network("10.0.0.9".into()));
    assert!(text.starts_with("Anything on the network of 10.0.0.9 can reach the catalogue"));
}

#[test]
fn the_catalogue_listens_only_while_both_settings_are_on() {
    let mut apps = apps(ListenAddress::AllNetworks);
    assert!(apps.listening());
    apps.server_enabled = false;
    assert!(!apps.listening());
    assert_eq!(apps.notice(), None);
    apps.server_enabled = true;
    apps.sharing = false;
    assert!(!apps.listening());
    apps.sharing = true;
    apps.listen_error = Some("in use".into());
    assert!(!apps.listening());
}
