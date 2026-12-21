use super::*;

fn home() -> Attached {
    Attached::new("192.168.1.20", "router 192.168.1.1 a4:2b:b0:11:22:33")
}

fn cafe() -> Attached {
    Attached::new("192.168.1.20", "router 192.168.1.1 f0:9f:c2:aa:bb:cc")
}

fn vpn() -> Attached {
    Attached::new("100.64.0.7", "utun4 100.64.0.7")
}

#[test]
fn sharing_pauses_on_a_network_of_the_address_that_the_user_did_not_share_on() {
    let shared = vec![home().mark];
    let all = ListenAddress::AllNetworks;
    let one = ListenAddress::Network("192.168.1.20".into());
    assert!(!pauses(&all, &shared, &[home()]));
    assert!(pauses(&all, &shared, &[cafe()]));
    // "All networks" listens on every network: a new one pauses it.
    assert!(pauses(&all, &shared, &[home(), vpn()]));
    // One network listens only on its address: another network does not pause it.
    assert!(!pauses(&one, &shared, &[home(), vpn()]));
    // The same address on another network pauses it.
    assert!(pauses(&one, &shared, &[cafe()]));
    assert!(!pauses(&ListenAddress::ThisMac, &[], &[cafe()]));
}

#[test]
fn sharing_on_adds_the_networks_of_the_address_and_keeps_the_newest() {
    let mut config = ServerConfig {
        listen: ListenAddress::Network("100.64.0.7".into()),
        ..ServerConfig::default()
    };
    share_on(&mut config, &[home(), vpn()]);
    assert_eq!(config.shared_networks, vec![vpn().mark]);
    config.listen = ListenAddress::AllNetworks;
    share_on(&mut config, &[home(), vpn()]);
    assert_eq!(config.shared_networks, vec![vpn().mark, home().mark]);
    for n in 0..MAX_SHARED_NETWORKS {
        share_on(
            &mut config,
            &[Attached::new("10.0.0.2", &format!("net {n}"))],
        );
    }
    assert_eq!(config.shared_networks.len(), MAX_SHARED_NETWORKS);
    assert!(!config.shared_networks.contains(&vpn().mark));
    assert_eq!(
        config.shared_networks.last().map(String::as_str),
        Some("net 31")
    );
}
