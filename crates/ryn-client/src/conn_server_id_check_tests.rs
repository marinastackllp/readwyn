use super::*;

/// A server on 127.0.0.1 that greets each connection with `server_id` and lets the Mac
/// in. Gives its address.
fn serve(server_id: &'static str) -> String {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { return };
            std::thread::spawn(move || {
                let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                // The proof names the server ID too: the client refuses it there first.
                let Ok((mut read, mut write)) = fake::tls(stream, server_id) else {
                    return;
                };
                if read_frame::<Hello>(&mut read).is_err() {
                    return;
                }
                let greeting = fake::greeting(server_id, "Mac A");
                if write_frame(&mut write, &greeting, &[]).is_err() {
                    return;
                }
                if read_frame::<Opening>(&mut read).is_err() {
                    return;
                }
                let _ = write_frame(
                    &mut write,
                    &Admission::Welcome {
                        level: Level::Admin,
                    },
                    &[],
                );
            });
        }
    });
    address
}

fn identity() -> Identity {
    Identity {
        mac_id: "b".into(),
        mac_name: "Mac B".into(),
    }
}

#[core::prelude::v1::test]
fn a_greeting_with_a_path_as_its_server_id_is_refused() {
    for server_id in [
        "../../../../Documents",
        "/Users/v/Documents",
        "a/b",
        "..",
        "",
    ] {
        let address = serve(server_id);
        let endpoint = Endpoint::Tcp(address);
        match Link::open(&endpoint, &identity(), Some(&fake::paired(server_id))) {
            Err(Failure::Unreachable(_)) => {}
            Ok(link) => panic!(
                "the server ID {server_id:?} opened a link to {:?}",
                link.welcome.server_id
            ),
            Err(other) => panic!("the server ID {server_id:?} gave {other:?}"),
        }
        assert!(
            matches!(
                Link::status(&endpoint, &identity(), &|_, _| Ok(())),
                Err(Failure::Unreachable(_))
            ),
            "the status check accepted the server ID {server_id:?}"
        );
    }
}

#[core::prelude::v1::test]
fn a_greeting_with_a_device_id_as_its_server_id_opens() {
    let address = serve("0123456789abcdef0123456789abcdef");
    let paired = fake::paired("0123456789abcdef0123456789abcdef");
    let link =
        Link::open(&Endpoint::Tcp(address), &identity(), Some(&paired)).expect("the link opens");
    assert_eq!(link.welcome.server_id, "0123456789abcdef0123456789abcdef");
    assert_eq!(link.welcome.level, Level::Admin);
}

#[core::prelude::v1::test]
fn the_server_id_check_keeps_ids_of_the_device_id_form_and_refuses_the_rest() {
    assert!(plain_server_id("0123456789abcdef0123456789abcdef"));
    assert!(plain_server_id("server-y-device-id"));
    assert!(plain_server_id("fuzz_server"));
    assert!(plain_server_id(&"a".repeat(MAX_SERVER_ID)));
    assert!(!plain_server_id(&"a".repeat(MAX_SERVER_ID + 1)));
    assert!(!plain_server_id(""));
    assert!(!plain_server_id("."));
    assert!(!plain_server_id("a.b"));
    assert!(!plain_server_id("a/b"));
    assert!(!plain_server_id("a\\b"));
    assert!(!plain_server_id("a\0b"));
    assert!(!plain_server_id("é"));
}

/// A server ID is the device ID of the server's Mac: lower-case hex digits. A server that
/// gives the ID of a paired server in upper case would share its folders in `Offline/`
/// and `Remote/` on a volume that ignores letter case, without its pin
/// (`docs/security.md`).
#[core::prelude::v1::test]
fn sec_a_server_id_with_an_upper_case_letter_is_refused_before_hello() {
    use std::sync::atomic::{AtomicBool, Ordering};
    const UPPER: &str = "0123456789ABCDEF0123456789ABCDEF";
    assert!(!plain_server_id(UPPER));
    assert!(!plain_server_id("server-Y"));

    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let came = std::sync::Arc::new(AtomicBool::new(false));
    let noted = came.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { return };
            let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
            let Ok((mut read, _write)) = fake::tls(stream, UPPER) else {
                continue;
            };
            if read_frame::<Hello>(&mut read).is_ok() {
                noted.store(true, Ordering::SeqCst);
            }
        }
    });
    let failure = Link::status(&Endpoint::Tcp(address), &identity(), &|_, _| Ok(()))
        .expect_err("the server ID in upper case is refused");
    assert!(matches!(failure, Failure::Unreachable(_)), "{failure:?}");
    std::thread::sleep(Duration::from_millis(200));
    assert!(
        !came.load(Ordering::SeqCst),
        "this Mac sent Hello to a server whose ID has an upper-case letter"
    );
}
