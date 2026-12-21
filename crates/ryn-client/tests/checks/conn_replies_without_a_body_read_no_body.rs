// The answer of a typed call and the answer of `PutFile` carry no body. A server that
// announces a body of 1 GiB there does not make this Mac read or wait for it: the call
// fails from the announced length (`docs/security.md`).

use std::io::{BufReader, BufWriter, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc;
use std::time::Duration;

use ryn_client::conn::{Endpoint, Identity, Pool};
use ryn_client::files;
use ryn_protocol::wire::{Call, Hello, Opening, Reply, read_frame, write_frame};

/// Writes the header of a frame that announces a body of `body_len` bytes, and no body.
fn announce(write: &mut impl Write, header: &Reply, body_len: u64) -> std::io::Result<()> {
    let json = serde_json::to_vec(header).map_err(std::io::Error::other)?;
    write.write_all(&(json.len() as u32).to_be_bytes())?;
    write.write_all(&json)?;
    write.write_all(&body_len.to_be_bytes())?;
    write.flush()
}

/// Lets the Mac in, then answers each call with a header that announces 1 GiB of body,
/// and holds the connection open. A check of a stalled connection gets the proof only.
fn serve(stream: TcpStream) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(20)))?;
    let (read, write) = crate::fake::tls(stream, "big")?;
    let mut read = BufReader::new(read);
    let mut write = BufWriter::new(write);
    let _ = read_frame::<Hello>(&mut read)?;
    write_frame(&mut write, &crate::fake::greeting("big", "Big Mac"), &[])?;
    let _ = read_frame::<Opening>(&mut read)?;
    write_frame(&mut write, &crate::fake::welcome(), &[])?;
    loop {
        let (call, _) = read_frame::<Call>(&mut read)?;
        let value = match call {
            Call::PutFile { .. } => serde_json::json!("/srv/uploads/1/x"),
            _ => serde_json::Value::Null,
        };
        announce(&mut write, &Reply::Ok(value), 1 << 30)?;
    }
}

fn pool() -> Pool {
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
    Pool::new(
        Endpoint::Tcp(address),
        Identity {
            mac_id: "mac-v".into(),
            mac_name: "Mac V".into(),
        },
        Some(crate::fake::paired("big")),
    )
}

/// Runs `call` on a thread and gives its result if it comes within 3 s: less than the
/// stall time of a connection (4 s), so a call that waits for the body does not end.
fn within_3_s<T: Send + 'static>(call: impl FnOnce() -> T + Send + 'static) -> Option<T> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(call());
    });
    rx.recv_timeout(Duration::from_secs(3)).ok()
}

#[test]
fn sec_a_typed_call_reads_no_body() {
    let result = within_3_s(|| pool().call::<serde_json::Value>(Call::Ping))
        .expect("a typed call fails at once on an answer that announces a body");
    assert!(
        result.is_err(),
        "a typed call took an answer with a body of 1 GiB"
    );
}

#[test]
fn sec_the_answer_of_an_upload_reads_no_body() {
    let result = within_3_s(|| files::upload_bytes(&pool(), "x", None, b"some bytes"))
        .expect("an upload fails at once on an answer that announces a body");
    assert!(
        result.is_err(),
        "an upload took an answer with a body of 1 GiB"
    );
}
