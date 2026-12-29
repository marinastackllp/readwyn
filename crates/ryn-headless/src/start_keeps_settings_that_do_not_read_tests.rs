use std::path::Path;

use ryn_api::{ListenAddress, Network, ServerStatus};
use ryn_server::ServerConfig;

use super::{network_lines, turn_on};

fn after_the_start(app_support: &Path, held: &str) -> String {
    let file = ServerConfig::file(app_support);
    std::fs::write(&file, held).unwrap();
    turn_on(app_support).unwrap();
    std::fs::read_to_string(&file).unwrap()
}

#[test]
fn settings_that_do_not_parse_stay() {
    let dir = tempfile::tempdir().unwrap();
    for held in [
        r#"{"enabled": true, "listen": {"kind": "all-networks"}, "port": 4000,}"#,
        r#"{"enabled": true, "listen": {"kind": "all-networks"}, "port": 73130}"#,
        "",
    ] {
        assert_eq!(after_the_start(dir.path(), held), held);
    }
}

#[cfg(unix)]
#[test]
fn settings_that_do_not_read_stay() {
    let dir = tempfile::tempdir().unwrap();
    let file = ServerConfig::file(dir.path());
    // A link to itself gives an error at each read, also for root.
    std::os::unix::fs::symlink(&file, &file).unwrap();

    turn_on(dir.path()).unwrap();

    assert_eq!(std::fs::read_link(&file).unwrap(), file);
}

#[test]
fn the_first_start_listens_on_every_network() {
    let dir = tempfile::tempdir().unwrap();

    turn_on(dir.path()).unwrap();

    let config = ServerConfig::read(dir.path()).unwrap();
    assert!(config.enabled);
    assert_eq!(config.listen, ListenAddress::AllNetworks);
}

#[test]
fn a_later_start_turns_the_server_on_and_keeps_the_other_settings() {
    let dir = tempfile::tempdir().unwrap();
    let mut config = ServerConfig {
        listen: ListenAddress::Network("192.168.1.20".into()),
        port: 4000,
        ..ServerConfig::default()
    };
    config.save(dir.path()).unwrap();

    turn_on(dir.path()).unwrap();

    config.enabled = true;
    assert_eq!(ServerConfig::read(dir.path()).unwrap(), config);
}

#[test]
fn only_the_networks_that_the_server_listens_on_show() {
    let network = |name: &str, ip: &str| Network {
        name: name.into(),
        ip: ip.into(),
    };
    let mut status = ServerStatus {
        port: 7313,
        networks: vec![
            network("Ethernet", "192.168.1.20"),
            network("tailscale0", "100.64.0.2"),
        ],
        ..ServerStatus::default()
    };
    assert_eq!(network_lines(&status), Vec::<String>::new());

    status.addresses = vec!["192.168.1.20:7313".into()];
    assert_eq!(network_lines(&status), ["Ethernet · 192.168.1.20:7313"]);
}

#[test]
fn a_server_that_listens_on_this_machine_only_says_so() {
    let status = ServerStatus {
        enabled: true,
        listen: ListenAddress::ThisMac,
        port: 7313,
        networks: vec![Network {
            name: "Ethernet".into(),
            ip: "192.168.1.20".into(),
        }],
        ..ServerStatus::default()
    };
    let label = if cfg!(target_os = "macos") {
        "This Mac only"
    } else {
        "This computer only"
    };
    assert_eq!(network_lines(&status), [label]);
}
