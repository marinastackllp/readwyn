use std::net::TcpListener;

use ryn_client::conn::{Endpoint, Link};
use ryn_protocol::cpace::Role;
use ryn_protocol::keys::HybridKey;
use ryn_protocol::tls;
use ryn_protocol::wire::{
    Admission, Hello, MacStatus, Opening, PairStep, ServerProof, read_frame, write_frame,
};
use ryn_server::pairing;

use crate::fake;

const CODE: &str = "271828";
const ID: &str = "server-x";

fn confirms(listener: &TcpListener, guess: &str) -> bool {
    let (stream, _) = listener.accept().unwrap();
    let config = tls::server_config(&fake::key().ed25519_seed());
    let mut stream = tls::accept(config, stream).unwrap();
    let exporter = tls::server_exporter(&stream.conn).unwrap();
    let proof = ServerProof::new(fake::key(), &exporter, ID);
    write_frame(&mut stream, &proof, &[]).unwrap();
    let (hello, _) = read_frame::<Hello>(&mut stream).unwrap();
    let mut greeting = fake::greeting(ID, "Server X");
    greeting.status = MacStatus::Unknown;
    write_frame(&mut stream, &greeting, &[]).unwrap();
    let (opening, _) = read_frame::<Opening>(&mut stream).unwrap();
    let Opening::PairWithCode { message } = opening else {
        panic!("{opening:?}");
    };
    let of_the_mac = hex::decode(message).unwrap();
    let (state, message) = pairing::start(guess, ID, &hello.mac_id, &exporter, Role::Responder);
    let message = hex::encode(message);
    write_frame(&mut stream, &Admission::Cpace { message }, &[]).unwrap();
    let (step, _) = read_frame::<PairStep>(&mut stream).unwrap();
    let PairStep::Confirm { confirmation } = step else {
        panic!("{step:?}");
    };
    let refused = Admission::Refused {
        status: MacStatus::Unknown,
        message: "The code is not right.".into(),
    };
    write_frame(&mut stream, &refused, &[]).unwrap();
    let key = pairing::finish(state, Role::Responder, &of_the_mac).unwrap();
    key.verify_confirmation(Role::Initiator, &hex::decode(confirmation).unwrap())
}

#[test]
fn sec_pairing_proof_does_not_reveal_the_code_offline() {
    for (guess, is_confirmed) in [("000000", false), (CODE, true)] {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let endpoint = Endpoint::Tcp(listener.local_addr().unwrap().to_string());
        let server = std::thread::spawn(move || confirms(&listener, guess));
        let key = HybridKey::generate();
        let link = Link::pair_with_code(&endpoint, &fake::identity(), &key, CODE, &|_| None);
        assert!(link.is_err(), "{guess}: the server refused the pairing");
        assert_eq!(server.join().unwrap(), is_confirmed, "{guess}");
    }
}
