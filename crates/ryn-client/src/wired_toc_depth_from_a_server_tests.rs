//! The table of contents that another server sends gets the levels of the reader of a
//! book (`docs/security.md`, `MAX_TOC_DEPTH`): an entry deeper than the deepest level goes
//! on it. A hostile server sends the depths 0, `u32::MAX`, 100,000, and 1.

use std::net::{TcpListener, TcpStream};
use std::sync::mpsc;
use std::time::Duration;

use ryn_api::toc::MAX_TOC_DEPTH;
use ryn_protocol::wire::{Admission, Hello, Opening, Reply, read_frame, write_frame};

use super::*;
use crate::conn::{Endpoint, Identity, fake};

/// The answer of the server to `OpenReader`: one chapter and four entries.
fn reader_book() -> serde_json::Value {
    serde_json::json!({
        "book": 1,
        "title": "Zoo Book",
        "chapters": ["OEBPS/text/ch1.xhtml"],
        "chapter_lengths": [16],
        "toc": [
            {"title": "Part One", "depth": 0, "chapter": 0, "offset": 0},
            {"title": "Deepest", "depth": u32::MAX, "chapter": 0, "offset": 4},
            {"title": "Jump", "depth": 100_000, "chapter": 0, "offset": 8},
            {"title": "Back", "depth": 1, "chapter": 0, "offset": 12}
        ],
        "position": null
    })
}

/// Serves one connection as a paired server that answers each `OpenReader` with
/// [`reader_book`].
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
            Call::OpenReader { .. } => Reply::Ok(reader_book()),
            _ => Reply::Ok(serde_json::Value::Null),
        };
        write_frame(&mut write, &reply, &[])?;
    }
}

#[test]
fn sec_the_contents_of_a_server_stay_within_the_levels_of_the_reader() {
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
        let _ = send.send(wired.open_reader(&LibraryId("l".into()), BookId(1)));
    });
    let reader = receive
        .recv_timeout(Duration::from_secs(10))
        .expect("the call returns within 10 s")
        .expect("the book opens");
    let depths: Vec<u32> = reader.toc.iter().map(|entry| entry.depth).collect();
    assert_eq!(depths, vec![0, MAX_TOC_DEPTH - 1, MAX_TOC_DEPTH - 1, 1]);
    let titles: Vec<&str> = reader.toc.iter().map(|e| e.title.as_str()).collect();
    assert_eq!(titles, vec!["Part One", "Deepest", "Jump", "Back"]);
}
