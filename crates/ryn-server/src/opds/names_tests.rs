use super::*;

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|n| (*n).to_owned()).collect()
}

/// A web page that points a name of its own at this Mac (DNS rebinding) sends that name
/// as `Host`. The catalogue does not answer it (`docs/security.md`).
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

/// An address, `localhost`, a `.local` name, and a name without a dot are this Mac: no
/// web page on the internet can give them.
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

/// A request without `Host` (HTTP/1.0) does not come from a browser, which always sends it.
#[test]
fn a_request_without_a_host_is_answered() {
    assert!(host_allowed(None, &[]));
}

/// A `Host` that is not a name or an address is not this Mac.
#[test]
fn a_host_with_other_characters_is_not_this_mac() {
    for host in [
        "",
        " ",
        "mac.local/x",
        "mac local",
        "[fe80::1",
        "mac.local:port",
    ] {
        assert!(!host_allowed(Some(host), &[]), "{host:?}");
    }
}

/// A name on the list of the owner is this Mac, with its port, in any letter case.
#[test]
fn a_name_on_the_list_is_this_mac() {
    let list = names(&["mac.home", "nas.example.com"]);
    assert!(host_allowed(Some("mac.home"), &list));
    assert!(host_allowed(Some("Mac.Home:7314"), &list));
    assert!(host_allowed(Some("nas.example.com."), &list));
    assert!(!host_allowed(Some("other.home"), &list));
    assert!(!host_allowed(Some("x.mac.home"), &list));
}

/// The list keeps each name once, in lower case, without a last dot, in the order of the
/// owner.
#[test]
fn clean_names_keeps_each_name_once_in_lower_case() {
    assert_eq!(
        clean_names(&names(&[" Mac.Home ", "nas.example.com.", "mac.home", ""])).unwrap(),
        names(&["mac.home", "nas.example.com"])
    );
}

/// A name with a character that a name of a host cannot have, a name that is too long,
/// and a list over the limit are refused.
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
