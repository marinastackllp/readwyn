use std::io::{BufReader, BufWriter};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;

use ryn_api::Level;
use ryn_client::Wired;
use ryn_client::conn::{Endpoint, Identity, Pool};
use ryn_client::device::DeviceCopy;
use ryn_protocol::wire::{Admission, Call, Hello, Opening, Reply, read_frame, write_frame};

/// The path that the malicious server names: the device database with a "." part.
const S40_PATH: &str = "./.kobo/KoboReader.sqlite";

const S40_GARBAGE: &[u8] = b"garbage bytes of the attacker";

/// Serves one connection as a malicious server: the handshake, then the answers to
/// `DeviceChanges` and `GetFile`.
fn s40_serve(stream: TcpStream) -> std::io::Result<()> {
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
            Call::DeviceChanges { .. } => {
                let changed = serde_json::json!([S40_PATH]);
                write_frame(&mut write, &Reply::Ok(changed), &[])?;
            }
            Call::GetFile { .. } => {
                write_frame(&mut write, &Reply::Ok(serde_json::Value::Null), S40_GARBAGE)?;
            }
            _ => write_frame(&mut write, &Reply::Ok(serde_json::Value::Null), &[])?,
        }
    }
}

#[test]
fn sec_write_back_checks_the_database_for_a_path_with_a_dot_part() {
    let base = std::env::temp_dir().join(format!(
        "ryn-sec-s40-3-{}-write-back-dot-path",
        std::process::id()
    ));
    let mount = base.join("volumes").join("KOBOeReader");
    std::fs::create_dir_all(mount.join(".kobo")).unwrap();
    let database = mount.join(".kobo/KoboReader.sqlite");
    std::fs::write(&database, b"the device database as this Mac copied it").unwrap();
    std::fs::write(mount.join(".kobo/version"), b"N000000000000,4.38.21908").unwrap();
    std::fs::create_dir_all(mount.join("books")).unwrap();
    std::fs::write(mount.join("books/Book.epub"), b"a book of the user").unwrap();

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { break };
            std::thread::spawn(move || {
                let _ = s40_serve(stream);
            });
        }
    });

    // The reading of the user during the sync: the device database changes after the copy.
    const NEWER: &[u8] = b"the device database with newer reading data";

    let copies = base.join("copies");
    let backups = base.join("backups");
    let mount_for_call = mount.clone();
    let database_for_call = database.clone();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let result = (|| {
            let copy = DeviceCopy::make(&mount_for_call, &copies, &backups)?;
            let mut copy = copy.with_server_path(PathBuf::from("/server/uploads/KOBOeReader"));
            std::fs::write(&database_for_call, NEWER).unwrap();
            let pool = Pool::new(
                Endpoint::Tcp(address),
                Identity {
                    mac_id: "mac-v".into(),
                    mac_name: "Mac V".into(),
                },
                Some(crate::fake::paired("evil")),
            );
            let wired = Wired::local(pool);
            copy.write_back(&wired)
        })();
        let _ = tx.send(result.map(|_| ()).map_err(|e| e.message));
    });
    // The write-back should refuse with "The device changed during the sync".
    let result = rx
        .recv_timeout(Duration::from_secs(10))
        .expect("the write-back finished within 10 s");

    let now = std::fs::read(&database).unwrap();
    assert_eq!(
        now,
        NEWER.to_vec(),
        "the write-back overwrote the changed device database {} with the bytes of the \
         server ({:?}) for the path {S40_PATH:?}, without the check that the device did \
         not change; result {result:?}",
        database.display(),
        String::from_utf8_lossy(&now),
    );
}
