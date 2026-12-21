use super::*;

/// A Kobo copy with an empty mount and copy folder under `base`.
pub(super) fn kobo_copy(base: &Path) -> DeviceCopy {
    let mount = base.join("mount").join("KOBOeReader");
    let root = base.join("copies").join("x").join("device");
    fs::create_dir_all(&mount).unwrap();
    fs::create_dir_all(&root).unwrap();
    DeviceCopy {
        mount,
        root,
        card: None,
        on_card: false,
        hashes: BTreeMap::new(),
        server: Some(PathBuf::from("/server/uploads/KOBOeReader")),
        backups: base.join("backups"),
        backup: None,
        kindle: false,
        empty: Default::default(),
        name_limit: ryn_device::files::MAX_NAME_BYTES,
        left: LeftOut::default(),
        listing: false,
    }
}

/// Serves one connection as the server of another Mac: the handshake, then `changed` for
/// `DeviceChanges`, and the body `b"a book"` for each `GetFile`, whose path goes to
/// `asked`.
fn serve(
    stream: std::net::TcpStream,
    changed: Vec<String>,
    asked: std::sync::mpsc::Sender<PathBuf>,
) -> std::io::Result<()> {
    use ryn_protocol::wire::{Admission, Call, Hello, Opening, Reply, read_frame, write_frame};
    stream.set_read_timeout(Some(std::time::Duration::from_secs(10)))?;
    let (read, write) = crate::conn::fake::tls(stream, "other")?;
    let mut read = std::io::BufReader::new(read);
    let mut write = std::io::BufWriter::new(write);
    let _ = read_frame::<Hello>(&mut read)?;
    let greeting = crate::conn::fake::greeting("other", "Other Mac");
    write_frame(&mut write, &greeting, &[])?;
    let _ = read_frame::<Opening>(&mut read)?;
    write_frame(
        &mut write,
        &Admission::Welcome {
            level: ryn_api::Level::Admin,
        },
        &[],
    )?;
    loop {
        let (call, _) = read_frame::<Call>(&mut read)?;
        match call {
            Call::DeviceChanges { .. } => {
                write_frame(&mut write, &Reply::Ok(serde_json::json!(changed)), &[])?;
            }
            Call::GetFile { path } => {
                let _ = asked.send(path);
                write_frame(&mut write, &Reply::Ok(serde_json::Value::Null), b"a book")?;
            }
            _ => write_frame(&mut write, &Reply::Ok(serde_json::Value::Null), &[])?,
        }
    }
}

/// A `Wired` of a fake server that names `changed`, and the receiver of the paths that
/// the server was asked for.
pub(super) fn wired_naming(changed: Vec<String>) -> (Wired, std::sync::mpsc::Receiver<PathBuf>) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let (asked_tx, asked_rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { break };
            let changed = changed.clone();
            let asked = asked_tx.clone();
            std::thread::spawn(move || {
                let _ = serve(stream, changed, asked);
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
    (Wired::local(pool), asked_rx)
}

/// The server names the changed paths, so it can name one path many times. The
/// write-back downloads each path once (`docs/security.md`).
#[test]
fn sec_the_write_back_downloads_each_named_path_once() {
    let base = tempfile::tempdir().unwrap();
    let mut copy = kobo_copy(base.path());
    let (wired, asked) = wired_naming(vec!["Books/New.epub".to_owned(); 50]);
    copy.write_back(&wired).unwrap();
    assert_eq!(asked.try_iter().count(), 1);
    assert_eq!(
        fs::read(copy.mount.join("Books/New.epub")).unwrap(),
        b"a book"
    );
}

/// The downloads of one write-back stop at their budget: the server names the count of
/// the files and their sizes, so without the budget it could make this Mac hold any
/// number of bytes (`docs/security.md`).
#[test]
fn sec_the_downloads_of_a_write_back_stop_at_their_budget() {
    let base = tempfile::tempdir().unwrap();
    let staging = base.path().join("staging");
    let (wired, asked) = wired_naming(vec!["Books/A.epub".to_owned(), "Books/B.epub".to_owned()]);
    let server = PathBuf::from("/server/uploads/KOBOeReader");
    // Each body has 6 bytes: the first fits the budget of 8 bytes, the second does not.
    let result = wired.device_changes(&server, &staging, 8, |_| true);
    assert!(result.is_err(), "{result:?}");
    assert!(asked.try_iter().count() <= 2);
    // The bodies fit a budget of 12 bytes.
    let staging = base.path().join("staging-2");
    let changes = wired
        .device_changes(&server, &staging, 12, |_| true)
        .unwrap();
    assert_eq!(changes.len(), 2);
}

/// The write-back keeps the downloaded bodies in a folder of files, not in memory, and
/// removes the folder when it ends.
#[test]
fn the_write_back_leaves_no_downloaded_body_behind() {
    let base = tempfile::tempdir().unwrap();
    let mut copy = kobo_copy(base.path());
    let (wired, _asked) = wired_naming(vec!["Books/New.epub".to_owned()]);
    copy.write_back(&wired).unwrap();
    let staged = staging_root(&copy.backups);
    let left = fs::read_dir(&staged).map(|d| d.count()).unwrap_or(0);
    assert_eq!(left, 0, "{}", staged.display());
}
