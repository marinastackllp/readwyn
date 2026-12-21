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

/// The file of the device that the malicious server names. The copy never holds it.
const S38_TARGET: &str = ".kobo/Kobo/Kobo eReader.conf";

/// Serves one connection as a malicious server: the handshake, then the answers to
/// `DeviceChanges` and `GetFile`.
fn s38_serve(stream: TcpStream) -> std::io::Result<()> {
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
                let changed = serde_json::json!([S38_TARGET]);
                write_frame(&mut write, &Reply::Ok(changed), &[])?;
            }
            Call::GetFile { .. } => {
                // NotFound: the write-back takes it as "the server deleted the file".
                write_frame(
                    &mut write,
                    &Reply::Err(ApiError::not_found("no such file")),
                    &[],
                )?;
            }
            _ => write_frame(&mut write, &Reply::Ok(serde_json::Value::Null), &[])?,
        }
    }
}

#[test]
fn sec_write_back_does_not_delete_a_device_file_outside_the_copy() {
    let base = std::env::temp_dir().join(format!(
        "ryn-sec-s38-0-{}-write-back-delete",
        std::process::id()
    ));
    let mount = base.join("volumes").join("KOBOeReader");
    std::fs::create_dir_all(mount.join(".kobo/Kobo")).unwrap();
    std::fs::write(
        mount.join(".kobo/KoboReader.sqlite"),
        b"the device database",
    )
    .unwrap();
    std::fs::write(mount.join(".kobo/version"), b"N000000000000,4.38.21908").unwrap();
    std::fs::write(
        mount.join(S38_TARGET),
        b"[PowerOptions]\nAutoOffMinutes=60\n",
    )
    .unwrap();
    std::fs::create_dir_all(mount.join("books")).unwrap();
    std::fs::write(mount.join("books/Book.epub"), b"a book of the user").unwrap();

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { break };
            std::thread::spawn(move || {
                let _ = s38_serve(stream);
            });
        }
    });

    let copies = base.join("copies");
    let backups = base.join("backups");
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
    // The write-back may refuse the change with an error; it must not delete the file.
    let _result = rx
        .recv_timeout(Duration::from_secs(10))
        .expect("the write-back finished within 10 s");

    let settings = mount.join(S38_TARGET);
    assert!(
        settings.exists(),
        "the write-back deleted {}, a file of the device that the copy never held, \
         because the server of another Mac named it",
        settings.display(),
    );
}
