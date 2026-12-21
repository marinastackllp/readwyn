use super::*;
use serde_json::json;

#[test]
fn an_instance_has_the_name_of_its_remote() {
    let incus = Incus::named("remote-a");
    assert_eq!(incus.remote(), "remote-a");
    assert_eq!(incus.name("readwyn-work-1"), "remote-a:readwyn-work-1");
}

#[test]
fn the_list_gives_the_instance_of_the_exact_name() {
    let list = json!([
        {"name": "readwyn-work-10", "status": "Stopped"},
        {"name": "readwyn-work-1", "status": "Running"},
    ]);
    assert_eq!(find(&list, "readwyn-work-1").unwrap()["status"], "Running");
    assert!(find(&list, "readwyn-work-2").is_none());
    assert!(find(&json!({}), "readwyn-work-1").is_none());
}

#[test]
fn the_address_is_the_global_ipv4_address_of_a_network_that_is_no_loopback() {
    let instance = json!({"state": {"network": {
        "Loopback Pseudo-Interface 1": {"addresses": [
            {"family": "inet", "scope": "global", "address": "127.0.0.2"}
        ]},
        "eth0": {"addresses": [
            {"family": "inet6", "scope": "global", "address": "fd42::5"},
            {"family": "inet", "scope": "link", "address": "169.254.0.5"},
            {"family": "inet", "scope": "global", "address": "192.0.2.5"}
        ]},
        "lo": {"addresses": [
            {"family": "inet", "scope": "global", "address": "127.0.0.1"}
        ]}
    }}});
    assert_eq!(ipv4(&instance).as_deref(), Some("192.0.2.5"));
    assert_eq!(ipv4(&json!({"state": {"network": null}})), None);
}
