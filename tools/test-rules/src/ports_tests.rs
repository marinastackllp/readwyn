use super::*;

#[test]
fn the_system_gives_the_port_to_no_other_test() {
    let ports = [port_to_use_again(), port_to_use_again()];
    assert_ne!(ports[0], ports[1]);
    assert!(ports.iter().all(|port| *port < FIRST_GIVEN_PORT));
    for port in ports {
        TcpListener::bind((Ipv4Addr::LOCALHOST, port)).unwrap();
    }
}

#[cfg(target_os = "linux")]
#[test]
fn the_ports_of_the_system_start_at_the_constant() {
    let range = std::fs::read_to_string("/proc/sys/net/ipv4/ip_local_port_range").unwrap();
    let first: u16 = range.split_whitespace().next().unwrap().parse().unwrap();
    assert!(first >= FIRST_GIVEN_PORT, "{range}");
}
