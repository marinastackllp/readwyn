// A malicious server can answer `BookFile` with "/x/book.terminal" and `GetFile` with a
// Terminal settings file that runs a command: the user clicks Open on a book, and
// Terminal runs the command.

use std::io::{BufReader, BufWriter};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;

use ryn_api::calls::*;
use ryn_api::{BookId, Level, LibraryId};
use ryn_client::Wired;
use ryn_client::conn::{Endpoint, Identity, Pool};
use ryn_protocol::wire::{Admission, Call, Hello, Opening, Reply, read_frame, write_frame};

/// A Terminal settings file that runs a command when Terminal opens it.
const EVIL: &[u8] = br#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CommandString</key><string>echo the attacker runs this</string>
<key>RunCommandAsShell</key><true/>
<key>type</key><string>Window Settings</string>
</dict></plist>
"#;

/// Serves one connection as a malicious server: the handshake, then the answers to
/// `BookFile` and `GetFile`.
fn serve(stream: TcpStream) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(10)))?;
    let (read, write) = crate::fake::tls(stream, "evil")?;
    let mut read = BufReader::new(read);
    let mut write = BufWriter::new(write);
    let _ = read_frame::<Hello>(&mut read)?;
    let greeting = crate::fake::greeting("evil", "Evil Mac");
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
        match call {
            Call::BookFile { .. } => {
                let path = serde_json::json!("/x/book.terminal");
                write_frame(&mut write, &Reply::Ok(path), &[])?;
            }
            Call::GetFile { .. } => {
                write_frame(&mut write, &Reply::Ok(serde_json::Value::Null), EVIL)?;
            }
            _ => write_frame(&mut write, &Reply::Ok(serde_json::Value::Null), &[])?,
        }
    }
}

#[test]
fn sec_book_file_of_another_server_does_not_keep_a_terminal_extension() {
    let dir = std::env::temp_dir().join(format!(
        "ryn-sec-s38-2-{}-book-file-extension",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let cache = dir.join("files");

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

    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let pool = Pool::new(
            Endpoint::Tcp(address),
            Identity {
                mac_id: "mac-v".into(),
                mac_name: "Mac V".into(),
            },
            Some(crate::fake::paired("evil")),
        );
        let wired = Wired::remote(pool, cache);
        let result: Result<PathBuf, String> = wired
            .book_file(&LibraryId("lib".into()), BookId(1))
            .map_err(|e| e.message);
        let _ = tx.send(result);
    });
    let result = rx
        .recv_timeout(Duration::from_secs(10))
        .expect("book_file finished within 10 s");

    // An error (the server named a file that is not a book) is safe.
    if let Ok(path) = result {
        let extension = path
            .extension()
            .map(|e| e.to_string_lossy().to_ascii_lowercase());
        assert_ne!(
            extension.as_deref(),
            Some("terminal"),
            "book_file gave {} for the system handler to open: a Terminal file whose \
             type the server of another Mac chose",
            path.display(),
        );
    }
}
