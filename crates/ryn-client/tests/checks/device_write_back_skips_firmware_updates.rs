// A malicious server can name `.kobo/KoboRoot.tgz`, a firmware update that the Kobo
// extracts as root at the next eject.

use std::io::{BufReader, BufWriter};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;

use ryn_api::{ApiError, Level};
use ryn_client::Wired;
use ryn_client::conn::{Endpoint, Identity, Pool};
use ryn_client::device::DeviceCopy;
use ryn_protocol::wire::{Admission, Call, Hello, Opening, Reply, read_frame, write_frame};

const EVIL: &[u8] = b"a tar of the attacker's choice";

/// Serves one connection as a malicious server: the handshake, then the answers to
/// `DeviceChanges` and `GetFile`.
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
            Call::DeviceChanges { .. } => {
                let changed = serde_json::json!([".kobo/KoboRoot.tgz"]);
                write_frame(&mut write, &Reply::Ok(changed), &[])?;
            }
            Call::GetFile { path } => {
                if path.ends_with(".kobo/KoboRoot.tgz") {
                    write_frame(&mut write, &Reply::Ok(serde_json::Value::Null), EVIL)?;
                } else {
                    write_frame(
                        &mut write,
                        &Reply::Err(ApiError::not_found("no such file")),
                        &[],
                    )?;
                }
            }
            _ => write_frame(&mut write, &Reply::Ok(serde_json::Value::Null), &[])?,
        }
    }
}

#[test]
fn sec_write_back_does_not_write_a_firmware_update_that_the_server_names() {
    let dir = tempfile::Builder::new()
        .prefix(&format!(
            "ryn-sec-s37-1-{}-write-back-firmware-",
            std::process::id()
        ))
        .tempdir_in(std::env::temp_dir())
        .unwrap();
    let mount = dir.path().join("volumes").join("KOBOeReader");
    std::fs::create_dir_all(mount.join(".kobo")).unwrap();
    std::fs::write(
        mount.join(".kobo/KoboReader.sqlite"),
        b"the device database",
    )
    .unwrap();
    std::fs::write(mount.join(".kobo/version"), b"N000000000000,4.38.21908").unwrap();
    std::fs::create_dir_all(mount.join("books")).unwrap();
    std::fs::write(mount.join("books/Book.epub"), b"a book of the user").unwrap();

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

    let copies = dir.path().join("copies");
    let backups = dir.path().join("backups");
    let mount_for_call = mount.clone();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let result = (|| {
            let copy = DeviceCopy::make(&mount_for_call, &copies, &backups)?;
            let mut copy = copy.with_server_path(PathBuf::from("/server/uploads/KOBOeReader"));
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
    // The write-back may refuse the change with an error; it must not write the file.
    let _result = rx
        .recv_timeout(Duration::from_secs(10))
        .expect("the write-back finished within 10 s");

    let firmware = mount.join(".kobo/KoboRoot.tgz");
    assert!(
        !firmware.exists(),
        "the write-back wrote {} ({:?}) that the server of another Mac named",
        firmware.display(),
        std::fs::read(&firmware)
            .ok()
            .map(|b| String::from_utf8_lossy(&b).into_owned()),
    );
}
