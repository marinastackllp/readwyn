use super::fake::{identity, listen, serve};
use super::*;
use ryn_protocol::wire::Reply;

#[core::prelude::v1::test]
fn a_server_socket_of_this_user_opens_without_a_key() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("s.sock");
    let listener = ryn_protocol::local::UnixListener::bind(&path).unwrap();
    std::thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        let mut read = stream.try_clone().unwrap();
        let mut write = stream;
        read_frame::<Hello>(&mut read).unwrap();
        let greeting = Greeting {
            local: true,
            ..fake::greeting("a", "Mac A")
        };
        write_frame(&mut write, &greeting, &[]).unwrap();
        read_frame::<Opening>(&mut read).unwrap();
        let level = Level::Admin;
        write_frame(&mut write, &Admission::Welcome { level }, &[]).unwrap();
    });
    let link = Link::open(&Endpoint::Socket(path), &identity(), None).unwrap();
    assert_eq!(link.welcome.server_id, "a");
    assert_eq!(link.welcome.level, Level::Admin);
}

#[core::prelude::v1::test]
fn an_answer_over_the_body_limit_fails_and_one_within_it_comes() {
    let pool = serve(|_, _| (Reply::Ok(serde_json::Value::Null), vec![7; 64]));
    let refused = pool.call_raw_within(&Call::Ping, &[], 16);
    assert!(
        refused.is_err(),
        "an answer with a body of 64 bytes passed a limit of 16 bytes"
    );
    let (_, body) = pool
        .call_raw_within(&Call::Ping, &[], 64)
        .expect("an answer within the limit comes");
    assert_eq!(body.len(), 64);
    let (_, body) = pool
        .call_raw(&Call::Ping, &[])
        .expect("a call without a limit of its own comes");
    assert_eq!(body.len(), 64);
}

#[core::prelude::v1::test]
fn sec_a_greeting_that_announces_a_body_fails_at_once() {
    let (listener, address) = listen();
    let checked = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let waited = checked.clone();
    std::thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        let (mut read, mut write) = fake::tls(stream, "a").unwrap();
        read_frame::<Hello>(&mut read).unwrap();
        let greeting = serde_json::to_vec(&fake::greeting("a", "Mac A")).unwrap();
        let mut frame = (greeting.len() as u32).to_be_bytes().to_vec();
        frame.extend(greeting);
        frame.extend((1u64 << 30).to_be_bytes());
        write.write_all(&frame).unwrap();
        write.flush().unwrap();
        // The client connects again only to check a silent server.
        let check = listener.accept();
        waited.store(true, std::sync::atomic::Ordering::SeqCst);
        drop(check);
    });
    let paired = fake::paired("a");
    let opened = Link::open(&Endpoint::Tcp(address), &identity(), Some(&paired));
    assert!(opened.is_err(), "a greeting with a body opened a link");
    assert!(
        !checked.load(std::sync::atomic::Ordering::SeqCst),
        "the open waited for the body of the greeting"
    );
}

#[core::prelude::v1::test]
fn a_call_to_a_server_that_stopped_shows_no_path_and_no_words_of_the_system() {
    let dir = tempfile::tempdir().unwrap();
    let socket = dir.path().join("server.sock");
    drop(ryn_protocol::local::UnixListener::bind(&socket).unwrap());
    let pool = Pool::new(Endpoint::Socket(socket), identity(), None);
    let error = pool.call_raw(&Call::Ping, &[]).unwrap_err();
    assert_eq!(error.kind, ErrorKind::Network);
    assert_eq!(error.message, text!("client-server-stopped"));
}
