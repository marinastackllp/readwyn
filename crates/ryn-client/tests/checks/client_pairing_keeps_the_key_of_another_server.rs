use ryn_api::calls::*;
use ryn_api::{Level, LinkState};

use crate::two_computers::Computer;

const ID: &str = "0123456789abcdef0123456789abcdef";

#[test]
fn sec_pairing_with_a_server_that_claims_another_id_keeps_the_key_of_that_server() {
    let (other, here) = (Computer::with_id(ID), Computer::new());
    let key = here.store_pairing_with(ID);

    let code = other.client.new_pairing_code(Level::Admin).unwrap().code;
    let address = other.server.tcp_address().unwrap().to_string();
    let _ = here.client.connect_to(&address);
    let state = here.client.pair_with_code(&code).map(|c| c.state);
    assert_ne!(state.ok(), Some(LinkState::Connected));
    assert_eq!(here.pairing_key(ID), Some(key));
}
