//! The copy of a Kobo that this Mac makes for the server of another Mac follows no
//! symbolic link of the device. A Kobo that another person prepared must not make this
//! Mac copy a file of this Mac (here a key in `~/.ssh`), or the names of the files of a
//! folder of this Mac, into the copy that goes to the server of the other Mac.
//!
//! `docs/security.md`, "Rules for every boundary": a file that the app reads from a
//! device must be a regular file, and the open does not follow a symbolic link; a walk of
//! a folder of a device does not follow a link. "Files from outside": a file outside the
//! libraries never reaches a server.

use super::*;

use std::io;
use std::net::TcpStream;
use std::sync::mpsc;
use std::time::Duration;

/// A file of this Mac, outside the device.
const SECRET: &[u8] = b"-----BEGIN OPENSSH PRIVATE KEY----- the key of this Mac";

/// Every file under `root`, without following a link, with its bytes.
fn files_under(root: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_owned()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir).unwrap().flatten() {
            let kind = entry.file_type().unwrap();
            if kind.is_dir() {
                stack.push(entry.path());
            } else if kind.is_file() {
                out.push((entry.path(), fs::read(entry.path()).unwrap()));
            }
        }
    }
    out
}

/// A Kobo whose owner put symbolic links on it: `.readwyn/notes` and `metadata.calibre`
/// lead to a key of this Mac, and `Books` leads to the documents of this Mac. Returns the
/// mount of the device.
#[cfg(unix)]
fn prepared_kobo(base: &Path) -> PathBuf {
    let home = base.join("home");
    let secret = home.join(".ssh").join("id_ed25519");
    fs::create_dir_all(secret.parent().unwrap()).unwrap();
    fs::write(&secret, SECRET).unwrap();
    let documents = home.join("Documents");
    fs::create_dir_all(&documents).unwrap();
    fs::write(documents.join("Tax return 2026.pdf"), b"%PDF-1.7 private").unwrap();

    let mount = base.join("Volumes").join("KOBOeReader");
    fs::create_dir_all(mount.join(".kobo")).unwrap();
    fs::write(mount.join(".kobo/version"), b"N000000000000,4.38.21908").unwrap();
    fs::create_dir_all(mount.join(".readwyn")).unwrap();
    fs::write(
        mount.join(".readwyn/device-id"),
        b"0123456789abcdef0123456789abcdef\n",
    )
    .unwrap();
    std::os::unix::fs::symlink(&secret, mount.join(".readwyn/notes")).unwrap();
    std::os::unix::fs::symlink(&secret, mount.join("metadata.calibre")).unwrap();
    std::os::unix::fs::symlink(&documents, mount.join("Books")).unwrap();
    mount
}

#[cfg(unix)]
#[test]
fn sec_the_device_copy_takes_no_file_of_this_mac_through_a_link() {
    let base = tempfile::tempdir().unwrap();
    let mount = prepared_kobo(base.path());
    let copy = DeviceCopy::make(
        &mount,
        &base.path().join("cache").join("Device copies"),
        &base.path().join("backups"),
    )
    .unwrap();

    // The regular files of the device are in the copy: the copy works.
    assert!(
        copy.root().join(".readwyn/device-id").is_file(),
        "the copy lacks the identity file of the device"
    );
    for (path, bytes) in files_under(copy.root()) {
        assert_ne!(
            bytes,
            SECRET,
            "the copy of the device holds a file of this Mac that a symbolic link on \
             the device leads to: {}",
            path.display()
        );
        assert_ne!(
            path.file_name().and_then(|n| n.to_str()),
            Some("Tax return 2026.pdf"),
            "the copy of the device names a file of a folder of this Mac that a \
             symbolic link on the device leads to: {}",
            path.display()
        );
    }
}

/// Serves one connection as the server of another Mac: the handshake, then each
/// `PutFile` goes to `sent` with its body.
fn serve_uploads(stream: TcpStream, sent: mpsc::Sender<(String, Vec<u8>)>) -> io::Result<()> {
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
        let (call, body) = read_frame::<Call>(&mut read)?;
        match call {
            Call::PutFile { name, dir, .. } => {
                let stored = format!("/server/uploads/{}/{name}", dir.unwrap_or_default());
                let _ = sent.send((name, body));
                write_frame(&mut write, &Reply::Ok(serde_json::json!(stored)), &[])?;
            }
            _ => write_frame(&mut write, &Reply::Ok(serde_json::Value::Null), &[])?,
        }
    }
}

/// The whole way of a sync with the server of another Mac (`Client::on_device_copy`):
/// the copy, then its upload. The key of this Mac reaches the other Mac.
#[cfg(unix)]
#[test]
fn sec_no_file_of_this_mac_goes_to_the_other_mac_with_the_device_copy() {
    let base = tempfile::tempdir().unwrap();
    let mount = prepared_kobo(base.path());
    let copy = DeviceCopy::make(
        &mount,
        &base.path().join("cache").join("Device copies"),
        &base.path().join("backups"),
    )
    .unwrap();

    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let (sent_tx, sent_rx) = mpsc::channel();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { break };
            let sent = sent_tx.clone();
            std::thread::spawn(move || {
                let _ = serve_uploads(stream, sent);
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
    crate::files::upload_folder(&pool, copy.root()).unwrap();

    let sent: Vec<(String, Vec<u8>)> = sent_rx.try_iter().collect();
    assert!(
        sent.iter().any(|(name, _)| name == ".readwyn/device-id"),
        "the upload lacks the identity file of the device: {:?}",
        sent.iter().map(|(name, _)| name).collect::<Vec<_>>()
    );
    for (name, body) in &sent {
        assert_ne!(
            body.as_slice(),
            SECRET,
            "the upload of the device copy sent a file of this Mac to the other Mac \
             as {name}"
        );
        assert!(
            !name.ends_with("Tax return 2026.pdf"),
            "the upload of the device copy sent the name of a file of this Mac to the \
             other Mac: {name}"
        );
    }
}
