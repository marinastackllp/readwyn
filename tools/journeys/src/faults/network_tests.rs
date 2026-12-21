use super::*;

fn server() -> Target {
    Target::Server {
        ip: "127.0.0.2".into(),
        port: 7400,
    }
}

#[cfg(target_os = "linux")]
#[test]
fn the_cut_on_linux_drops_then_refuses_the_route_of_the_other_computer() {
    assert_eq!(
        cut_script(&server(), Cut::Drop).unwrap(),
        "ip route replace blackhole 127.0.0.2/32 table local\n"
    );
    assert_eq!(
        cut_script(&server(), Cut::Refuse).unwrap(),
        "ip route replace unreachable 127.0.0.2/32 table local\n"
    );
    let internet = cut_script(&Target::Internet, Cut::Drop).unwrap_err();
    assert!(internet.contains("no download fault"), "{internet}");
    assert_eq!(
        teardown_script(),
        "while ip route del 127.0.0.2/32 table local 2>/dev/null; do :; done\n"
    );
}

#[cfg(target_os = "macos")]
#[test]
fn the_cut_on_macos_blocks_the_port_both_ways_on_the_loopback() {
    let drop = cut_script(&server(), Cut::Drop).unwrap();
    assert!(drop.contains("block drop quick on lo0 proto tcp from any to any port = 7400"));
    assert!(drop.contains("block drop quick on lo0 proto tcp from any port = 7400 to any"));
    assert!(drop.contains("pfctl -E"));
    let refuse = cut_script(&server(), Cut::Refuse).unwrap();
    assert!(refuse.contains("block return quick on lo0"));
    let internet = cut_script(&Target::Internet, Cut::Drop).unwrap();
    assert!(internet.contains("block drop quick proto tcp from any to any port = 443"));
    let teardown = teardown_script();
    assert!(teardown.contains("pfctl -q -f /etc/pf.conf"));
    assert!(teardown.contains("pfctl -q -X"));
}

#[test]
fn a_network_without_a_cut_mends_nothing() {
    let mut network = Network::default();
    assert!(network.mend().is_ok());
    assert_eq!(server().describe(), "the other computer at 127.0.0.2:7400");
}

#[test]
fn the_leftovers_of_a_cut_are_its_routes_and_its_rules() {
    let table = "local 127.0.0.0/8 dev lo proto kernel scope host src 127.0.0.1\n\
                 unreachable 127.0.0.2\n\
                 local 127.0.0.1 dev lo proto kernel scope host src 127.0.0.1\n";
    assert_eq!(cut_routes(table, "127.0.0.2"), ["unreachable 127.0.0.2"]);
    assert!(cut_routes("local 127.0.0.2 dev lo\n", "127.0.0.2").is_empty());
    let rules = "scrub-anchor \"com.apple/*\" all fragment reassemble\n\
                 block return quick on lo0 proto tcp from any to any port = 52741\n\
                 anchor \"com.apple/*\" all\n";
    assert_eq!(
        cut_rules(rules, 52741),
        ["block return quick on lo0 proto tcp from any to any port = 52741"]
    );
    assert!(cut_rules("anchor \"com.apple/*\" all\n", 52741).is_empty());
}
