// An answer that this version cannot read gives a message for the user that names the
// other device, not the words of the JSON parser ("a bad answer: invalid type: …").
// Developer text does not reach the UI.

use std::io::{BufReader, BufWriter};
use std::net::{TcpListener, TcpStream};

use ryn_client::conn::{Endpoint, Identity, Pool};
use ryn_client::files;
use ryn_protocol::wire::{Call, Hello, Opening, Reply, read_frame, write_frame};

/// Lets the Mac in, then answers each call with a value that no call of this version
/// gives: an object with a number where a web address is.
fn serve(stream: TcpStream) -> std::io::Result<()> {
    let (read, write) = crate::fake::tls(stream, "odd")?;
    let mut read = BufReader::new(read);
    let mut write = BufWriter::new(write);
    let _ = read_frame::<Hello>(&mut read)?;
    write_frame(&mut write, &crate::fake::greeting("odd", "Odd Mac"), &[])?;
    let _ = read_frame::<Opening>(&mut read)?;
    write_frame(&mut write, &crate::fake::welcome(), &[])?;
    loop {
        let _ = read_frame::<Call>(&mut read)?;
        let value = serde_json::json!({ "url": 7 });
        write_frame(&mut write, &Reply::Ok(value), &[])?;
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
        Some(crate::fake::paired("odd")),
    )
}

fn assert_for_the_user(message: &str) {
    assert!(message.contains("Odd Mac"), "{message}");
    assert!(!message.contains("bad answer"), "{message}");
    assert!(!message.contains("invalid type"), "{message}");
    assert!(!message.contains("expected"), "{message}");
}

#[test]
fn an_answer_that_does_not_read_names_the_other_device() {
    let pool = pool();
    let error = pool.call::<Vec<String>>(Call::Ping).unwrap_err();
    assert_for_the_user(&error.message);
    let error = files::upload_bytes(&pool, "x", None, b"some bytes").unwrap_err();
    assert_for_the_user(&error.message);
}
