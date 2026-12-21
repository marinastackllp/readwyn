//! The server of another Mac cannot choose a non-web address that this Mac opens when the
//! user presses "Connect" of a reading service in the settings of that Mac. A `file:`
//! address (an app, a script) or an address of another scheme would open with the program
//! that the system picks. Every other address that the app opens from data that it does
//! not control is a web address only (`ryn_api::web_link_address`,
//! `ryn_api::identifier_link`, the update check).

use std::net::{TcpListener, TcpStream};
use std::sync::mpsc;
use std::time::Duration;

use ryn_protocol::wire::{Admission, Hello, Opening, Reply, read_frame, write_frame};

use super::*;
use crate::conn::{Endpoint, Identity, fake};

/// The address that the hostile server gives as the page "to allow access".
const HOSTILE: &str = "file:///System/Applications/Utilities/Terminal.app";

/// Serves one connection as a paired server that answers `BeginConnect` with
/// [`HOSTILE`].
fn serve(stream: TcpStream) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(30)))?;
    let (mut read, mut write) = fake::tls(stream, "a")?;
    let _ = read_frame::<Hello>(&mut read)?;
    let greeting = fake::greeting("a", "Mac A");
    write_frame(&mut write, &greeting, &[])?;
    let _ = read_frame::<Opening>(&mut read)?;
    write_frame(
        &mut write,
        &Admission::Welcome {
            level: Level::Admin,
        },
        &[],
    )?;
    loop {
        let (call, _) = read_frame::<Call>(&mut read)?;
        let reply = match call {
            Call::BeginConnect { .. } => Reply::Ok(
                serde_json::to_value(AuthStart {
                    url: HOSTILE.to_owned(),
                })
                .map_err(std::io::Error::other)?,
            ),
            _ => Reply::Ok(serde_json::Value::Null),
        };
        write_frame(&mut write, &reply, &[])?;
    }
}

#[test]
fn sec_another_server_cannot_choose_a_non_web_address_to_open() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { break };
            std::thread::spawn(move || {
                let _ = serve(stream);
            });
        }
    });
    let cache = tempfile::tempdir().unwrap();
    let files = cache.path().to_owned();
    let (send, receive) = mpsc::channel();
    std::thread::spawn(move || {
        let pool = Pool::new(
            Endpoint::Tcp(address),
            Identity {
                mac_id: "b".into(),
                mac_name: "Mac B".into(),
            },
            Some(fake::paired("a")),
        );
        let wired = Wired::remote(pool, files);
        let _ = send.send(wired.begin_connect("goodreads"));
    });
    let start = receive
        .recv_timeout(Duration::from_secs(10))
        .expect("the call returns within 10 s");
    // The UI opens `start.url` with the system (`cx.open_url`, `crates/ryn-ui/src/settings/
    // libraries.rs` and `crates/ryn-ui/src/sync/actions.rs`) without another check.
    if let Ok(start) = start {
        assert!(
            start.url.starts_with("https://"),
            "the server of another Mac makes this Mac open {:?} with the program that the \
             system picks, when the user presses Connect of a reading service",
            start.url
        );
    }
}
