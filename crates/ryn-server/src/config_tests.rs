use super::*;

#[test]
fn the_server_starts_with_this_mac_only() {
    let config = ServerConfig::default();
    assert!(!config.enabled);
    assert_eq!(config.listen, ListenAddress::ThisMac);
    assert!(config.menu_bar_icon);
    assert!(!config.opds);
    assert_eq!(config.opds_port, 7314);
}

#[test]
fn the_settings_survive_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(ServerConfig::load(dir.path()), ServerConfig::default());
    let config = ServerConfig {
        enabled: true,
        listen: ListenAddress::AllNetworks,
        port: 7400,
        menu_bar_icon: false,
        opds: true,
        opds_port: 7401,
        opds_names: vec!["mac.home".to_owned()],
        shared_networks: vec!["router 192.168.1.1 a4:2b:b0:11:22:33".to_owned()],
    };
    config.save(dir.path()).unwrap();
    assert_eq!(ServerConfig::load(dir.path()), config);
}

#[test]
fn a_network_shows_the_name_that_macos_gives_its_interface() {
    let names: HashMap<String, String> = [
        ("en0".to_owned(), "Wi-Fi".to_owned()),
        ("en5".to_owned(), "USB 10/100/1000 LAN".to_owned()),
    ]
    .into();
    let found = vec![
        ("en5".to_owned(), "10.0.0.5".to_owned()),
        ("utun3".to_owned(), "10.8.0.2".to_owned()),
        ("en0".to_owned(), "192.168.1.20".to_owned()),
        ("en0".to_owned(), "192.168.1.20".to_owned()),
    ];
    assert_eq!(
        named_networks(found, &names),
        [
            Network {
                name: "Wi-Fi".into(),
                ip: "192.168.1.20".into()
            },
            Network {
                name: "USB 10/100/1000 LAN".into(),
                ip: "10.0.0.5".into()
            },
            Network {
                name: "utun3".into(),
                ip: "10.8.0.2".into()
            },
        ]
    );
}

#[test]
fn every_network_of_this_mac_has_a_name() {
    for network in networks() {
        assert!(!network.name.is_empty(), "{network:?}");
        assert!(
            network.ip.parse::<std::net::Ipv4Addr>().is_ok(),
            "{network:?}"
        );
    }
}

#[test]
fn only_an_open_server_has_addresses() {
    let networks = vec![Network {
        name: "en0".into(),
        ip: "192.168.1.20".into(),
    }];
    assert!(addresses(&ListenAddress::ThisMac, 7313, &networks).is_empty());
    assert_eq!(
        addresses(&ListenAddress::AllNetworks, 7313, &networks),
        ["192.168.1.20:7313"]
    );
}

#[test]
fn a_network_of_windows_is_named_by_the_type_of_its_adapter() {
    assert_eq!(
        windows_network_name(71, "WLAN"),
        text!("server-network-wifi")
    );
    assert_eq!(
        windows_network_name(6, "Ethernet 2"),
        text!("server-network-ethernet")
    );
    assert_eq!(windows_network_name(53, "Proton VPN"), "Proton VPN");
}

/// A key of a newer version stays in `server.json` when the server writes the file again
/// (`ryn_core::kept_json`).
#[test]
fn a_rewrite_of_server_json_keeps_the_keys_of_a_newer_version() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(
        ServerConfig::file(dir.path()),
        r#"{"enabled": true, "port": 4000, "future": {"on": 1}}"#,
    )
    .unwrap();
    let mut config = ServerConfig::read(dir.path()).unwrap();
    config.port = 4001;
    config.write(dir.path()).unwrap();
    let file: serde_json::Value =
        serde_json::from_slice(&fs::read(ServerConfig::file(dir.path())).unwrap()).unwrap();
    assert_eq!(file["future"], serde_json::json!({"on": 1}));
    assert_eq!(file["port"], 4001);
}

/// An address of a newer version does not make `server.json` damaged: the server listens
/// on this Mac only, the most closed address, and a rewrite keeps the address until the
/// user changes the setting.
#[test]
fn an_unknown_listen_address_listens_on_this_mac_only_and_stays() {
    let dir = tempfile::tempdir().unwrap();
    let file = ServerConfig::file(dir.path());
    fs::write(
        &file,
        r#"{"enabled": true, "listen": {"kind": "tunnel", "address": "t1"}}"#,
    )
    .unwrap();
    let mut config = ServerConfig::read(dir.path()).unwrap();
    assert_eq!(config.listen, ListenAddress::ThisMac);
    assert!(config.enabled);
    let read = |file: &Path| -> serde_json::Value {
        serde_json::from_slice(&fs::read(file).unwrap()).unwrap()
    };
    config.port = 4001;
    config.write(dir.path()).unwrap();
    assert_eq!(
        read(&file)["listen"],
        serde_json::json!({"kind": "tunnel", "address": "t1"})
    );
    config.listen = ListenAddress::AllNetworks;
    config.write(dir.path()).unwrap();
    assert_eq!(
        read(&file)["listen"],
        serde_json::json!({"kind": "all-networks"})
    );
}
