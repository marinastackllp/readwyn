use super::*;
#[cfg(unix)]
use std::ffi::CString;
use std::net::{IpAddr, Ipv4Addr, UdpSocket};

#[cfg(unix)]
fn is_interface(name: &str) -> bool {
    let Ok(c) = CString::new(name) else {
        return false;
    };
    // SAFETY: if_nametoindex reads a valid C string.
    unsafe { libc::if_nametoindex(c.as_ptr()) != 0 }
}

/// The source address that the system picks for the default route, if this host has
/// one. A UDP connect sends no packet: it only looks up the route.
fn default_route_ip() -> Option<Ipv4Addr> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    // 192.0.2.1 is TEST-NET-1 (RFC 5737): no packet goes there.
    socket.connect("192.0.2.1:9").ok()?;
    match socket.local_addr().ok()?.ip() {
        IpAddr::V4(ip) if !ip.is_unspecified() && !ip.is_loopback() && !ip.is_link_local() => {
            Some(ip)
        }
        _ => None,
    }
}

#[test]
fn mut_a_settings_file_without_fields_gives_the_defaults() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(ServerConfig::file(dir.path()), b"{}").unwrap();
    let loaded = ServerConfig::load(dir.path());
    assert_eq!(loaded.port, 7313);
    assert_eq!(loaded.port, ryn_api::server::DEFAULT_PORT);
    assert!(loaded.menu_bar_icon, "the menu bar icon is on by default");
    assert_eq!(loaded.opds_port, ryn_api::DEFAULT_OPDS_PORT);
    assert_eq!(loaded, ServerConfig::default());
    assert_eq!(ServerConfig::default().port, 7313);
}

#[test]
fn mut_the_host_name_is_the_name_of_the_system() {
    let out = std::process::Command::new("hostname").output().unwrap();
    assert!(out.status.success());
    let expected = String::from_utf8_lossy(&out.stdout)
        .trim()
        .trim_end_matches(".local")
        .to_owned();
    assert!(!expected.is_empty(), "the system has no host name");
    assert_eq!(hostname(), Some(expected));
}

#[test]
fn mut_the_mac_name_is_the_computer_name_of_sharing() {
    let computer = std::process::Command::new("/usr/sbin/scutil")
        .args(["--get", "ComputerName"])
        .output()
        .ok()
        .filter(|out| out.status.success())
        .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_owned())
        .filter(|name| !name.is_empty());
    let expected = computer.unwrap_or_else(|| hostname().unwrap_or_else(|| "This Mac".to_owned()));
    assert!(!expected.is_empty());
    assert_eq!(mac_name(), expected);
}

#[cfg(unix)]
#[test]
fn mut_each_interface_address_is_an_ipv4_address_of_this_host() {
    let found = interface_addresses();
    for (name, ip) in &found {
        assert!(is_interface(name), "{name} {ip}");
        let parsed: Ipv4Addr = ip.parse().unwrap_or_else(|e| panic!("{name} {ip}: {e}"));
        assert!(!parsed.is_loopback(), "{name} {ip}");
        assert!(!parsed.is_unspecified(), "{name} {ip}");
        assert!(!parsed.is_link_local(), "{name} {ip}");
        // Only an address of this host can be bound.
        UdpSocket::bind((parsed, 0)).unwrap_or_else(|e| panic!("{name} {ip}: {e}"));
    }
    if let Some(ip) = default_route_ip() {
        assert!(
            found.iter().any(|(_, a)| *a == ip.to_string()),
            "{ip} is not in {found:?}"
        );
    }
}

#[test]
fn mut_the_network_of_the_default_route_is_listed() {
    let Some(ip) = default_route_ip() else {
        ryn_test_rules::skip("this host has no IPv4 default route: the test does not run");
        return;
    };
    let networks = networks();
    assert!(
        networks.iter().any(|n| n.ip == ip.to_string()),
        "{ip} is not in {networks:?}"
    );
}

#[cfg(unix)]
#[test]
fn mut_the_interface_names_name_interfaces_of_this_host() {
    let names = interface_names();
    for interface in names.keys() {
        assert!(!interface.is_empty(), "{names:?}");
    }
    // Every Mac has a network interface that System Settings names (Wi-Fi, Ethernet,
    // Thunderbolt Bridge). On Linux, an interface of a network device has a name.
    #[cfg(target_os = "macos")]
    let expect_one = true;
    #[cfg(not(target_os = "macos"))]
    let expect_one = std::fs::read_dir("/sys/class/net").is_ok_and(|entries| {
        entries
            .flatten()
            .any(|e| e.path().join("device").exists() || e.path().join("wireless").exists())
    });
    if expect_one {
        assert!(
            names.keys().any(|interface| is_interface(interface)),
            "no name is of an interface of this host: {names:?}"
        );
    }
}
