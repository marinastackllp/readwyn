//! The state "Unreachable" of the other Mac says the fault of the network that stopped
//! the call (`docs/storage.md`, "Faults of the computer").

use super::*;
use ryn_api::fault::Fault;

#[test]
fn a_portal_of_a_hotel_network_says_so() {
    for fault in [
        Fault::NetworkPortal,
        Fault::NetworkOffline,
        Fault::NetworkLost,
        Fault::NetworkSlow,
    ] {
        assert_eq!(
            unreachable_message(&fault.message(), "Other Mac"),
            fault.message()
        );
    }
}

#[test]
fn another_network_error_says_that_the_other_mac_cannot_be_reached() {
    assert_eq!(
        unreachable_message("a server that stopped", "Other Mac"),
        text!("client-cant-reach", name = "Other Mac")
    );
}
