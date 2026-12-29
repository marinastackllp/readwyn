#![cfg(unix)]

use super::*;

fn flag(value: libc::c_int) -> u32 {
    value as u32
}

#[test]
fn only_an_interface_that_is_up_and_not_the_loopback_is_listed() {
    let up = flag(libc::IFF_UP);
    let loopback = flag(libc::IFF_LOOPBACK);
    let running = flag(libc::IFF_RUNNING);
    let network = flag(libc::IFF_BROADCAST) | flag(libc::IFF_MULTICAST);
    for (what, flags, listed) in [
        ("an open network", up | running | network, true),
        ("a network with no other flag", up, true),
        ("no flag", 0, false),
        ("a network that is off", network, false),
        ("a cable without the interface", running, false),
        ("the loopback", up | loopback | running, false),
        ("the loopback that is off", loopback, false),
    ] {
        assert_eq!(is_up_and_not_loopback(flags), listed, "{what}");
    }
}
