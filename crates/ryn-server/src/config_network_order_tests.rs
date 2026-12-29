use super::*;

fn first_address(found: &[(&str, &str)], physical: &[&str], default_route: &str) -> String {
    let found = found
        .iter()
        .map(|(interface, ip)| ((*interface).to_owned(), (*ip).to_owned()))
        .collect();
    let networks = named_networks(
        found,
        &HashMap::new(),
        |interface| physical.contains(&interface),
        Some(default_route.to_owned()),
    );
    let first = networks[0].ip.clone();
    assert_eq!(
        addresses(&ListenAddress::AllNetworks, 7313, &networks)[0],
        format!("{first}:7313")
    );
    assert_eq!(
        catalogue_addresses(&ListenAddress::AllNetworks, 7314, &networks)[0],
        ryn_api::catalogue_address(&first, 7314)
    );
    first
}

#[test]
fn the_first_address_is_the_one_that_another_device_can_reach() {
    let docker = [
        ("br-5f2c", "172.18.0.1"),
        ("docker0", "172.17.0.1"),
        ("wlan0", "192.168.1.20"),
    ];
    let vpn = [("tun0", "10.8.0.2"), ("wlan0", "192.168.1.20")];
    let bridges = [("br-5f2c", "172.18.0.1"), ("br0", "192.168.1.30")];
    let cards = [("enp3s0", "10.0.0.5"), ("wlan0", "192.168.1.20")];
    for (what, found, physical, default_route, first) in [
        (
            "Wi-Fi beside container networks",
            &docker[..],
            &["wlan0"][..],
            "192.168.1.20",
            "192.168.1.20",
        ),
        (
            "a VPN that takes the default route",
            &vpn,
            &["wlan0"],
            "10.8.0.2",
            "192.168.1.20",
        ),
        ("two bridges", &bridges, &[], "192.168.1.30", "192.168.1.30"),
        (
            "two cards",
            &cards,
            &["enp3s0", "wlan0"],
            "192.168.1.20",
            "192.168.1.20",
        ),
    ] {
        assert_eq!(
            first_address(found, physical, default_route),
            first,
            "{what}"
        );
    }
}

#[test]
fn a_virtual_switch_of_windows_is_no_physical_network() {
    assert!(windows_physical(6, true));
    assert!(windows_physical(71, true));
    assert!(!windows_physical(6, false));
    assert!(!windows_physical(53, true));
}
