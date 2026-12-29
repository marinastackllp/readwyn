use super::fake::{hello_server, identity, listen};
use super::*;

/// The app makes the names of folders and secrets from the ID.
#[core::prelude::v1::test]
fn sec_a_server_id_that_is_no_plain_id_is_refused_before_hello() {
    for server_id in [
        "../../../../Documents",
        "a\\b",
        "..",
        "0123456789ABCDEF0123456789ABCDEF",
    ] {
        let (address, came) = hello_server(fake::key().clone(), move |e| {
            ServerProof::new(fake::key(), e, server_id)
        });
        let endpoint = Endpoint::Tcp(address.clone());
        let opened = Link::open(&endpoint, &identity(), Some(&fake::paired(server_id)));
        assert_eq!(opened.err(), Some(not_readwyn(&address)), "{server_id:?}");
        assert!(!came.recv().unwrap(), "{server_id:?} got Hello");
        let status = Link::status(&endpoint, &identity(), &|_, _| Ok(()));
        assert_eq!(status.err(), Some(not_readwyn(&address)), "{server_id:?}");
        assert!(!came.recv().unwrap(), "{server_id:?} got Hello");
    }
}

/// A server whose key belongs to the ID `proven`, and whose greeting has the ID `greets`.
fn serve(proven: &'static str, greets: &'static str) -> Endpoint {
    let (listener, address) = listen();
    std::thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        let (mut read, mut write) = fake::tls(stream, proven).unwrap();
        read_frame::<Hello>(&mut read).unwrap();
        write_frame(&mut write, &fake::greeting(greets, "Mac A"), &[]).unwrap();
        let level = Level::Admin;
        let _ = read_frame::<Opening>(&mut read);
        let _ = write_frame(&mut write, &Admission::Welcome { level }, &[]);
    });
    Endpoint::Tcp(address)
}

#[core::prelude::v1::test]
fn a_greeting_with_a_device_id_as_its_server_id_opens() {
    const ID: &str = "0123456789abcdef0123456789abcdef";
    let link = Link::open(&serve(ID, ID), &identity(), Some(&fake::paired(ID))).unwrap();
    assert_eq!(link.welcome.server_id, ID);
    assert_eq!(link.welcome.level, Level::Admin);
}

#[core::prelude::v1::test]
fn sec_a_greeting_with_another_server_id_than_the_proof_is_refused() {
    let endpoint = serve("a", "b");
    let opened = Link::open(&endpoint, &identity(), Some(&fake::paired("a")));
    assert_eq!(opened.err(), Some(not_readwyn(&endpoint.address())));
}
