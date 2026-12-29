use ryn_api::calls::*;
use ryn_api::{BookId, LibraryId, LinkState, Queued};

use crate::fake::{self, Answer, Connection, Fake};
use crate::two_computers::Computer;

const ID: &str = "0123456789abcdef0123456789abcdef";

#[test]
fn sec_impostor_with_the_paired_server_id_does_not_get_the_offline_queue() {
    let here = Computer::new();
    here.store_pairing_with(ID);
    let waits = Queued::Delete {
        library: LibraryId("library".into()),
        book: BookId(1),
        id: "highlight-1".into(),
    };
    here.offline_of(ID).push(&waits).unwrap();
    let impostor = Fake::serve(fake::greeting(ID, "Paired Mac"), |_| Answer::nothing());

    let connection = here.client.connect_to(&impostor.address);
    let state = connection.map(|connection| connection.state);
    assert_ne!(state.ok(), Some(LinkState::Connected));
    let only_its_own_proof = Connection {
        got_proof: true,
        ..Connection::default()
    };
    assert_eq!(impostor.ended_connection(), only_its_own_proof);
    assert_eq!(here.offline_of(ID).queued(), [waits]);
}
