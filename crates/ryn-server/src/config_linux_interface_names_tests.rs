#[cfg(all(unix, not(target_os = "macos")))]
use super::*;

#[cfg(all(unix, not(target_os = "macos")))]
fn make_interface(dir: &Path, name: &str, parts: &[&str]) {
    let interface = dir.join(name);
    fs::create_dir(&interface).unwrap();
    for part in parts {
        fs::create_dir(interface.join(part)).unwrap();
    }
}

#[cfg(all(unix, not(target_os = "macos")))]
#[test]
fn mut_final_a_wireless_interface_is_wi_fi_and_a_device_is_ethernet() {
    let dir = tempfile::tempdir().unwrap();
    // A wireless interface of a network device has both parts.
    make_interface(dir.path(), "wlan0", &["wireless", "device"]);
    make_interface(dir.path(), "wlp2s0", &["wireless"]);
    make_interface(dir.path(), "enp0s1", &["device"]);
    // A bridge, a VPN, and the loopback have no device.
    make_interface(dir.path(), "br0", &["bridge"]);
    make_interface(dir.path(), "tun0", &[]);
    make_interface(dir.path(), "lo", &[]);
    // `/sys/class/net` also holds a file that is no interface.
    fs::write(dir.path().join("bonding_masters"), "").unwrap();

    let names = interface_names_in(dir.path());

    let expected: HashMap<String, String> = [
        ("wlan0", "Wi-Fi"),
        ("wlp2s0", "Wi-Fi"),
        ("enp0s1", "Ethernet"),
    ]
    .into_iter()
    .map(|(interface, name)| (interface.to_owned(), name.to_owned()))
    .collect();
    assert_eq!(names, expected);
}

#[cfg(all(unix, not(target_os = "macos")))]
#[test]
fn mut_final_a_folder_without_interfaces_gives_no_names() {
    let dir = tempfile::tempdir().unwrap();
    assert!(interface_names_in(dir.path()).is_empty());
    assert!(interface_names_in(&dir.path().join("missing")).is_empty());
}

#[cfg(all(unix, not(target_os = "macos")))]
#[test]
fn mut_final_the_names_of_the_host_come_from_sys_class_net() {
    let names = interface_names();
    assert_eq!(names, interface_names_in(Path::new("/sys/class/net")));
    for (interface, name) in &names {
        assert!(!interface.is_empty());
        assert!(
            Path::new("/sys/class/net").join(interface).exists(),
            "{interface}"
        );
        assert!(name == "Wi-Fi" || name == "Ethernet", "{interface}: {name}");
    }
}
