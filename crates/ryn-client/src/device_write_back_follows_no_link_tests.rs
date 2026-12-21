//! The write-back of a device copy (a sync or a send with the server of another Mac)
//! writes through no symbolic link of the device. A folder of the device that is a link to
//! a folder of this Mac must not make the write-back replace a file of this Mac with the
//! bytes that the server sends.
//!
//! `docs/security.md`, "A connected Kobo or Kindle": "A device path that the app writes,
//! copies, or removes must stay on the device … No part of it on the device is a symbolic
//! link, because a link can point at a file of the Mac."

use super::*;

use std::io;
use std::net::TcpStream;
use std::time::Duration;

const MINE: &[u8] = b"my thesis, the only copy";

/// Serves one connection as the server of another Mac: the handshake, then `changed` for
/// `DeviceChanges`, and the bytes "a book from the server" for each `GetFile`.
fn serve_changes(stream: TcpStream, changed: Vec<String>) -> io::Result<()> {
    use ryn_protocol::wire::{Admission, Call, Hello, Opening, Reply, read_frame, write_frame};
    stream.set_read_timeout(Some(Duration::from_secs(10)))?;
    let (read, write) = crate::conn::fake::tls(stream, "other")?;
    let mut read = io::BufReader::new(read);
    let mut write = io::BufWriter::new(write);
    let _ = read_frame::<Hello>(&mut read)?;
    let greeting = crate::conn::fake::greeting("other", "Other Mac");
    write_frame(&mut write, &greeting, &[])?;
    let _ = read_frame::<Opening>(&mut read)?;
    write_frame(
        &mut write,
        &Admission::Welcome {
            level: ryn_api::Level::Reading,
        },
        &[],
    )?;
    loop {
        let (call, _) = read_frame::<Call>(&mut read)?;
        match call {
            Call::DeviceChanges { .. } => {
                write_frame(&mut write, &Reply::Ok(serde_json::json!(changed)), &[])?;
            }
            Call::GetFile { .. } => {
                write_frame(
                    &mut write,
                    &Reply::Ok(serde_json::Value::Null),
                    b"a book from the server",
                )?;
            }
            _ => write_frame(&mut write, &Reply::Ok(serde_json::Value::Null), &[])?,
        }
    }
}

#[cfg(unix)]
#[test]
fn sec_the_write_back_does_not_write_through_a_link_of_the_device() {
    let base = tempfile::tempdir().unwrap();
    // A folder of this Mac with a file of the user.
    let documents = base.path().join("home").join("Documents");
    fs::create_dir_all(&documents).unwrap();
    fs::write(documents.join("Thesis.pdf"), MINE).unwrap();

    // A Kobo whose folder `Books` is a link to that folder.
    let mount = base.path().join("mount").join("KOBOeReader");
    fs::create_dir_all(mount.join(".kobo")).unwrap();
    std::os::unix::fs::symlink(&documents, mount.join("Books")).unwrap();
    let root = base.path().join("copies").join("x").join("KOBOeReader");
    fs::create_dir_all(&root).unwrap();
    let mut copy = DeviceCopy {
        mount,
        root,
        card: None,
        on_card: false,
        hashes: BTreeMap::new(),
        server: Some(PathBuf::from("/server/uploads/macs/a/b/KOBOeReader")),
        backups: base.path().join("backups"),
        backup: None,
        kindle: false,
        empty: Default::default(),
        name_limit: ryn_device::files::MAX_NAME_BYTES,
        left: LeftOut::default(),
        listing: false,
    };

    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let changed = vec!["Books/Thesis.pdf".to_owned()];
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { break };
            let changed = changed.clone();
            std::thread::spawn(move || {
                let _ = serve_changes(stream, changed);
            });
        }
    });
    let pool = crate::conn::Pool::new(
        crate::conn::Endpoint::Tcp(address),
        crate::conn::Identity {
            mac_id: "mac-a".into(),
            mac_name: "Mac A".into(),
        },
        Some(crate::conn::fake::paired("other")),
    );
    let wired = Wired::local(pool);
    // An error is a correct answer too: the write-back may refuse the path.
    let _ = copy.write_back(&wired);

    assert_eq!(
        fs::read(documents.join("Thesis.pdf")).unwrap(),
        MINE,
        "the write-back of the device copy went through a symbolic link on the device \
         and replaced a file of this Mac"
    );
}
