use super::*;

#[test]
fn the_mark_of_macos_is_the_network_signature() {
    let output = "<dictionary> {\n  Addresses : <array> {\n    0 : 192.168.1.20\n  }\n  \
                  NetworkSignature : IPv4.Router=192.168.1.1;IPv4.RouterHardwareAddress=a4:2b:b0:11:22:33\n  \
                  Router : 192.168.1.1\n}\n";
    assert_eq!(
        scutil_signature(output).as_deref(),
        Some("IPv4.Router=192.168.1.1;IPv4.RouterHardwareAddress=a4:2b:b0:11:22:33")
    );
    assert_eq!(scutil_signature("  No such key\n"), None);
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
