use super::*;

/// `scutil` of a Mac with the address 192.168.1.20 on `en0`, whose router is at 192.168.1.1
/// and has the hardware address `router`. The key of an interface has no router: macOS
/// keeps it in the key of the network service.
fn scutil_of_a_mac(router: &str, commands: &str) -> String {
    let state = |interface: &str, address: &str, more: &str| {
        format!(
            "<dictionary> {{\n  Addresses : <array> {{\n    0 : {address}\n  }}\n  \
             ConfirmedInterfaceName : {interface}\n  InterfaceName : {interface}\n{more}  \
             SubnetMasks : <array> {{\n    0 : 255.255.255.0\n  }}\n}}\n"
        )
    };
    let signature = format!(
        "  NetworkSignature : IPv4.Router=192.168.1.1;IPv4.RouterHardwareAddress={router}\n  \
         Router : 192.168.1.1\n"
    );
    let other = "  NetworkSignature : IPv4.Router=10.0.0.1;IPv4.RouterHardwareAddress=00:11:22:33:44:55\n  \
                 Router : 10.0.0.1\n";
    commands
        .lines()
        .map(|command| match command {
            "list State:/Network/Service/[^/]+/IPv4" => {
                "  subKey [0] = State:/Network/Service/1A2B/IPv4\n  \
                 subKey [1] = State:/Network/Service/3C4D/IPv4\n  \
                 subKey [2] = State:/Network/Service/5E6F/IPv4\n"
                    .to_owned()
            }
            "show State:/Network/Service/1A2B/IPv4" => state("en5", "10.0.0.7", other),
            "show State:/Network/Service/3C4D/IPv4" => state("en0", "192.168.1.20", &signature),
            "show State:/Network/Service/5E6F/IPv4" => state("utun3", "10.8.0.2", ""),
            "show State:/Network/Interface/en0/IPv4" => {
                "<dictionary> {\n  Addresses : <array> {\n    0 : 192.168.1.20\n  }\n  \
                 BroadcastAddresses : <array> {\n    0 : 192.168.1.255\n  }\n  \
                 SubnetMasks : <array> {\n    0 : 255.255.255.0\n  }\n}\n"
                    .to_owned()
            }
            _ => "  No such key\n".to_owned(),
        })
        .collect()
}

#[test]
fn a_mac_with_the_same_address_at_home_and_in_a_cafe_has_two_marks() {
    let mark = |interface: &str, router: &str| {
        mac_router(interface, |commands| {
            Some(scutil_of_a_mac(router, commands))
        })
    };
    let home = mark("en0", "a4:2b:b0:11:22:33");
    assert_eq!(
        home.as_deref(),
        Some("IPv4.Router=192.168.1.1;IPv4.RouterHardwareAddress=a4:2b:b0:11:22:33")
    );
    assert_ne!(home, mark("en0", "f0:9f:c2:aa:bb:cc"));
    // A service without a router, and an interface without a service.
    assert_eq!(mark("utun3", "a4:2b:b0:11:22:33"), None);
    assert_eq!(mark("bridge100", "a4:2b:b0:11:22:33"), None);
}

#[test]
fn the_mark_of_linux_is_the_default_router_of_the_interface() {
    let route = "Iface\tDestination\tGateway \tFlags\tRefCnt\tUse\tMetric\tMask\n\
                 wlan0\t00000000\t0101A8C0\t0003\t0\t0\t600\t00000000\n\
                 wlan0\t0001A8C0\t00000000\t0001\t0\t0\t600\t00FFFFFF\n\
                 eth0\t0002A8C0\t00000000\t0001\t0\t0\t100\t00FFFFFF\n";
    let arp = "IP address       HW type     Flags       HW address            Mask     Device\n\
               192.168.1.1      0x1         0x2         a4:2b:b0:11:22:33     *        wlan0\n\
               192.168.2.7      0x1         0x2         00:11:22:33:44:55     *        eth0\n";
    let gateway = std::net::Ipv4Addr::from(0x0101_A8C0u32.to_ne_bytes()).to_string();
    let arp = arp.replace("192.168.1.1 ", &format!("{gateway} "));
    assert_eq!(
        linux_router("wlan0", route, &arp),
        Some(format!("router {gateway} a4:2b:b0:11:22:33"))
    );
    // No default route on the interface.
    assert_eq!(linux_router("eth0", route, &arp), None);
    // A router without a hardware address yet.
    let incomplete = arp.replace("a4:2b:b0:11:22:33", "00:00:00:00:00:00");
    assert_eq!(linux_router("wlan0", route, &incomplete), None);
}

/// Two cafés and a home with routers at the same address are three networks.
#[test]
fn routers_at_one_address_with_other_hardware_are_other_networks() {
    let route = "Iface\tDestination\tGateway\nwlan0\t00000000\t0101A8C0\n";
    let gateway = std::net::Ipv4Addr::from(0x0101_A8C0u32.to_ne_bytes()).to_string();
    let home = format!("h\n{gateway} 0x1 0x2 a4:2b:b0:11:22:33 * wlan0\n");
    let cafe = format!("h\n{gateway} 0x1 0x2 f0:9f:c2:aa:bb:cc * wlan0\n");
    assert_ne!(
        linux_router("wlan0", route, &home),
        linux_router("wlan0", route, &cafe)
    );
}
