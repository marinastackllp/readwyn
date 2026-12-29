use super::*;

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|n| (*n).to_owned()).collect()
}

#[test]
fn sec_a_host_of_another_name_is_not_this_mac() {
    for host in [
        "attacker.example.com",
        "attacker.example.com:7314",
        "ATTACKER.example.com.",
        "192.168.1.20.attacker.example",
        "mac.home",
    ] {
        assert!(!host_allowed(Some(host), &[]), "{host}");
    }
}

#[test]
fn an_address_or_a_local_name_is_this_mac() {
    for host in [
        "192.168.1.20",
        "192.168.1.20:7314",
        "[fe80::1]:7314",
        "[::1]",
        "localhost",
        "localhost:7314",
        "Sids-iMac.local",
        "sids-imac.local.:7314",
        "sids-imac",
        "SIDS-IMAC:7314",
    ] {
        assert!(host_allowed(Some(host), &[]), "{host}");
    }
}

#[test]
fn a_request_without_a_host_is_answered() {
    assert!(host_allowed(None, &[]));
}

#[test]
fn a_host_with_other_characters_is_not_this_mac() {
    for host in [
        "",
        " ",
        "mac.local/x",
        "mac local",
        "[fe80::1",
        "mac.local:port",
        "[evil.example]",
        "[::1]x",
    ] {
        assert!(!host_allowed(Some(host), &[]), "{host:?}");
    }
}

#[test]
fn a_name_on_the_list_is_this_mac() {
    let list = names(&["mac.home", "nas.example.com"]);
    assert!(host_allowed(Some("mac.home"), &list));
    assert!(host_allowed(Some("Mac.Home:7314"), &list));
    assert!(host_allowed(Some("nas.example.com."), &list));
    assert!(!host_allowed(Some("other.home"), &list));
    assert!(!host_allowed(Some("x.mac.home"), &list));
}

#[test]
fn clean_names_keeps_each_name_once_in_lower_case() {
    assert_eq!(
        clean_names(&names(&[" Mac.Home ", "nas.example.com.", "mac.home", ""])).unwrap(),
        names(&["mac.home", "nas.example.com"])
    );
}

#[test]
fn sec_clean_names_refuses_what_is_not_a_name() {
    for bad in [
        "a/b",
        "mac home",
        "mac..home",
        ".mac",
        "mac:7314",
        "[::1]",
        "-mac.home",
        "mäc.home",
    ] {
        assert!(clean_names(&names(&[bad])).is_err(), "{bad}");
    }
    let long = format!("{}.home", "a".repeat(64));
    assert!(clean_names(&[long]).is_err());
    let very_long = vec!["a".repeat(60); 5].join(".");
    assert!(clean_names(&[very_long]).is_err());
    let many: Vec<String> = (0..=MAX_NAMES).map(|i| format!("mac{i}.home")).collect();
    assert!(clean_names(&many).is_err());
    assert!(clean_names(&many[..MAX_NAMES]).is_ok());
}
