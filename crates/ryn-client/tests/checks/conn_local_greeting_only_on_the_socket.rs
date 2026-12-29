use ryn_api::LinkState;
use ryn_api::calls::*;
use ryn_client::{Endpoint, Link};
use ryn_protocol::wire::Greeting;

use crate::fake::{self, Answer, Connection, Fake};
use crate::two_computers::Computer;

fn local_greeting_over_tcp() -> Fake {
    let greeting = Greeting {
        local: true,
        ..fake::greeting("new-server", "Typed Address")
    };
    Fake::serve(greeting, |_| Answer::nothing())
}

fn assert_got_only_a_hello(device: &Fake) {
    let only_a_hello = Connection {
        got_proof: true,
        said_hello: true,
        opening: None,
    };
    assert_eq!(device.ended_connection(), only_a_hello);
    assert_eq!(device.count(|_| true), 0);
}

#[test]
fn sec_a_local_greeting_over_tcp_opens_no_link() {
    let device = local_greeting_over_tcp();
    let endpoint = Endpoint::Tcp(device.address.clone());
    let link = Link::open(&endpoint, &fake::identity(), None);
    assert!(link.is_err(), "a link without a pairing");
    assert_got_only_a_hello(&device);
}

#[test]
fn sec_a_local_greeting_over_tcp_does_not_connect_the_app() {
    let device = local_greeting_over_tcp();
    let mac = Computer::new();
    let connection = mac.client.connect_to(&device.address);
    let state = connection.map(|connection| connection.state);
    assert_ne!(state.ok(), Some(LinkState::Connected));
    assert_got_only_a_hello(&device);
}
