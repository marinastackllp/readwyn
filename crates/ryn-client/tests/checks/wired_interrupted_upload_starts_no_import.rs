// The server refuses a `PutFile` into an upload folder that the last connection of the
// Mac removed (`docs/engine/server.md`, "Files of another server"). The client must fail the
// whole import with that error, and never start the import on the folder.

use std::io::{BufReader, BufWriter};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

use ryn_api::calls::*;
use ryn_api::{ApiError, ErrorKind, ImportInto, Level};
use ryn_client::Wired;
use ryn_client::conn::{Endpoint, Identity, Pool};
use ryn_protocol::wire::{Admission, Call, Hello, Opening, Reply, read_frame, write_frame};
use ryn_server::server::interrupted_upload;

/// Serves one connection: the handshake, then the first `PutFile` stored, each later
/// `PutFile` refused as interrupted. Notes the name of each call in `calls`.
fn serve(stream: TcpStream, calls: Arc<Mutex<Vec<String>>>) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(30)))?;
    let (read, write) = crate::fake::tls(stream, "server")?;
    let mut read = BufReader::new(read);
    let mut write = BufWriter::new(write);
    let _ = read_frame::<Hello>(&mut read)?;
    let greeting = crate::fake::greeting("server", "Mac A");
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
            Call::PutFile { name, dir, .. } => {
                let mut calls = calls.lock().unwrap();
                let first = !calls.iter().any(|c| c == "PutFile");
                calls.push("PutFile".into());
                if first {
                    let dir = dir.unwrap_or_default();
                    let path = PathBuf::from("/uploads").join(dir).join(name);
                    Reply::Ok(serde_json::to_value(path).map_err(std::io::Error::other)?)
                } else {
                    Reply::Err(ApiError::invalid(interrupted_upload()))
                }
            }
            other => {
                let name = format!("{other:?}");
                let name = name.split([' ', '{', '(']).next().unwrap_or("").to_owned();
                calls.lock().unwrap().push(name);
                Reply::Ok(serde_json::Value::Null)
            }
        };
        write_frame(&mut write, &reply, &[])?;
    }
}

#[test]
fn sec_an_interrupted_upload_fails_the_import_and_starts_no_import() {
    let calibre = tempfile::tempdir().unwrap();
    ryn_fixtures::calibre::write_standard_library(calibre.path());
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let calls = Arc::new(Mutex::new(Vec::new()));
    let seen = calls.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { break };
            let calls = seen.clone();
            std::thread::spawn(move || {
                let _ = serve(stream, calls);
            });
        }
    });
    let cache = tempfile::tempdir().unwrap();
    let cache_path = cache.path().to_owned();
    let folder = calibre.path().to_owned();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let pool = Pool::new(
            Endpoint::Tcp(address),
            Identity {
                mac_id: "mac-b".into(),
                mac_name: "Mac B".into(),
            },
            Some(crate::fake::paired("server")),
        );
        let wired = Wired::remote(pool, cache_path);
        let started = wired.start_import(
            Some(folder),
            &ImportInto::NewLibrary("Imported".into()),
            &[],
        );
        let _ = tx.send(started);
    });
    let started = rx
        .recv_timeout(Duration::from_secs(20))
        .expect("start_import returns within 20 s");
    let error = started.expect_err("the import started on an interrupted upload");
    assert_eq!(error.kind, ErrorKind::Invalid);
    assert_eq!(error.message, interrupted_upload());
    let calls = calls.lock().unwrap();
    assert!(
        !calls.iter().any(|c| c == "StartImport"),
        "the client started the import: {calls:?}"
    );
    // The small files go on 8 connections at once (`PARALLEL` of `crates/ryn-client/src/files.rs`):
    // each connection sends its first file before a refusal can reach it, the connection of
    // the stored file sends one more, and no connection sends a file after a refusal.
    let sent = calls.iter().filter(|c| *c == "PutFile").count();
    assert!(
        (2..=9).contains(&sent),
        "the client sent more files after the refusal: {calls:?}"
    );
}
