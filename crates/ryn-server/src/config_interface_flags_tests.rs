// The flags and `is_up_and_not_loopback` exist only on macOS and Linux.
#![cfg(unix)]

use super::*;

fn flag(value: libc::c_int) -> u32 {
    value as u32
}

#[test]
fn mut_an_interface_that_is_down_is_not_listed() {
    // A Wi-Fi interface that is off: the system keeps its other flags.
    let down = flag(libc::IFF_BROADCAST) | flag(libc::IFF_MULTICAST);
    assert!(!is_up_and_not_loopback(down));
    assert!(!is_up_and_not_loopback(0));
    assert!(!is_up_and_not_loopback(flag(libc::IFF_RUNNING)));
}

#[test]
fn mut_an_interface_that_is_up_is_listed() {
    let up = flag(libc::IFF_UP)
        | flag(libc::IFF_BROADCAST)
        | flag(libc::IFF_RUNNING)
        | flag(libc::IFF_MULTICAST);
    assert!(is_up_and_not_loopback(up));
    assert!(is_up_and_not_loopback(flag(libc::IFF_UP)));
}

#[test]
fn mut_the_loopback_is_not_listed() {
    let loopback = flag(libc::IFF_UP)
        | flag(libc::IFF_LOOPBACK)
        | flag(libc::IFF_RUNNING)
        | flag(libc::IFF_MULTICAST);
    assert!(!is_up_and_not_loopback(loopback));
    assert!(!is_up_and_not_loopback(flag(libc::IFF_LOOPBACK)));
}
