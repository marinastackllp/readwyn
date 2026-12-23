use super::*;

/// A copy whose folder holds `held` (empty files) and whose hashes hold `hashed`.
fn copy_with(base: &Path, kindle: bool, held: &[&str], hashed: &[&str]) -> DeviceCopy {
    let mount = base
        .join("mount")
        .join(if kindle { "Kindle" } else { "KOBOeReader" });
    let root = base.join("copies").join("x").join("device");
    fs::create_dir_all(&mount).unwrap();
    fs::create_dir_all(&root).unwrap();
    for relative in held {
        let file = root.join(relative);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, b"").unwrap();
    }
    DeviceCopy {
        mount,
        root,
        card: None,
        on_card: false,
        hashes: hashed
            .iter()
            .map(|relative| ((*relative).to_owned(), sha256_hex(b"")))
            .collect(),
        server: None,
        backups: base.join("backups"),
        backup: None,
        kindle,
        empty: Default::default(),
        name_limit: ryn_device::files::MAX_NAME_BYTES,
        left: LeftOut::default(),
        listing: false,
    }
}

#[test]
fn a_kobo_write_back_takes_only_the_files_of_the_sync() {
    let base = tempfile::tempdir().unwrap();
    let copy = copy_with(
        base.path(),
        false,
        &[
            DATABASE,
            ".kobo/KoboReader.sqlite-wal",
            ".kobo/KoboReader.sqlite-journal",
            ".kobo/version",
            ".kobo/dict/dicthtml-fr.zip",
            ".readwyn/device-id",
            "Books/Held - Book.epub",
        ],
        &[
            DATABASE,
            ".kobo/KoboReader.sqlite-wal",
            ".kobo/KoboReader.sqlite-journal",
            ".kobo/version",
            ".readwyn/device-id",
        ],
    );
    for (relative, write) in [
        (DATABASE, true),
        (".kobo/KoboReader.sqlite-wal", true),
        (".kobo/KoboReader.sqlite-shm", true),
        (".kobo/KoboReader.sqlite-wal", false),
        (".kobo/KoboReader.sqlite-journal", false),
        (".readwyn/device-id", true),
        ("Books/Herbert - Dune.kepub.epub", true),
        ("Books/Herbert - Dune.cbz", true),
        ("Books/Held - Book.epub", true),
        ("Books/Held - Book.epub", false),
    ] {
        assert!(
            copy.accepts(relative, write),
            "a change of {relative} (write {write}) of a sync was refused"
        );
    }
    // Paths that the sync never changes, or that leave the device.
    for (relative, write) in [
        (".kobo/KoboRoot.tgz", true),
        (".kobo/Kobo/Kobo eReader.conf", true),
        (".kobo/Kobo/Kobo eReader.conf", false),
        (".kobo/dict/dicthtml-fr.zip", false),
        (".kobo/dict/dicthtml-fr.zip", true),
        (DATABASE, false),
        // A `-journal` file can name a file that SQLite deletes after the rollback.
        (".kobo/KoboReader.sqlite-journal", true),
        (".kobo/version", false),
        (".readwyn/device-id", false),
        (".kobo/kepub/store.epub", true),
        ("Books/Not Held.epub", false),
        ("Books/script.sh", true),
        ("./.kobo/KoboReader.sqlite", true),
        (".kobo//KoboReader.sqlite", true),
        ("Books/../.kobo/KoboRoot.tgz", true),
        ("../outside.epub", true),
        ("/etc/hosts", true),
        ("/Books/New.epub", true),
        ("", true),
    ] {
        assert!(
            !copy.accepts(relative, write),
            "a change of {relative:?} (write {write}) that the sync never makes was taken"
        );
    }
}

#[test]
fn a_kindle_write_back_takes_only_the_files_of_the_sync() {
    let base = tempfile::tempdir().unwrap();
    let copy = copy_with(
        base.path(),
        true,
        &[
            "documents/Dune - Frank Herbert.mobi",
            "documents/Dune - Frank Herbert.mbp",
            "documents/Emma.sdr/Emma.mbp1",
            "documents/My Clippings.txt",
            "system/version.txt",
            "system/vocabulary/vocab.db",
        ],
        &[
            "documents/Dune - Frank Herbert.mobi",
            "documents/Dune - Frank Herbert.mbp",
            "documents/Emma.sdr/Emma.mbp1",
            "documents/My Clippings.txt",
            "system/version.txt",
            "system/vocabulary/vocab.db",
            "system/vocabulary/vocab.db-wal",
            "system/vocabulary/vocab.db-shm",
        ],
    );
    for (relative, write) in [
        ("documents/Dune - Frank Herbert.mbp", true),
        ("documents/Emma.sdr/Emma.mbp1", true),
        (".readwyn/device-id", true),
        ("documents/A Sent Book - Readwyn Test.mobi", true),
        ("system/collections.json", true),
        ("documents/Dune - Frank Herbert.mobi", false),
        ("documents/Dune - Frank Herbert.mbp", false),
        ("documents/Emma.sdr/Emma.mbp1", false),
    ] {
        assert!(
            copy.accepts(relative, write),
            "a change of {relative} (write {write}) of a sync was refused"
        );
    }
    for (relative, write) in [
        ("A Sent Book.mobi", true),
        ("system/collections.json", false),
        ("system/userannotlog", true),
        ("system/version.txt", false),
        ("system/vocabulary/vocab.db", false),
        // Readwyn never writes `vocab.db`: a change of the server's copy of its files is
        // a change of a read of SQLite, never of the sync (`docs/devices/kindle.md`, "My
        // Words").
        ("system/vocabulary/vocab.db", true),
        ("system/vocabulary/vocab.db-wal", true),
        ("system/vocabulary/vocab.db-wal", false),
        ("system/vocabulary/vocab.db-shm", true),
        ("system/vocabulary/vocab.db-shm", false),
        ("documents/My Clippings.txt", false),
        ("documents/Not Held.mobi", false),
        ("documents/Not Held.mbp", false),
        ("documents/.hidden/Book.mobi", true),
        ("documents/./Dune - Frank Herbert.mbp", true),
        ("../outside/secret.json", true),
    ] {
        assert!(
            !copy.accepts(relative, write),
            "a change of {relative:?} (write {write}) that the sync never makes was taken"
        );
    }
}

#[test]
fn the_kindle_check_reads_only_plain_paths_of_regular_files() {
    let base = tempfile::tempdir().unwrap();
    let mut copy = copy_with(base.path(), true, &[], &[]);
    let outside = base.path().join("mount").join("secret.json");
    fs::write(&outside, b"a file of this Mac").unwrap();
    fs::create_dir_all(copy.mount.join("documents/Folder.mbp")).unwrap();
    let changes: Vec<(String, Option<Vec<u8>>)> = vec![
        ("../secret.json".to_owned(), Some(b"new".to_vec())),
        (
            outside.to_string_lossy().into_owned(),
            Some(b"new".to_vec()),
        ),
        ("documents/Folder.mbp".to_owned(), Some(b"new".to_vec())),
    ];
    copy.check_and_back_up_kindle(&changes).unwrap();
    assert!(copy.backup.is_none(), "{:?}", copy.backup);
    assert!(!base.path().join("backups").exists());
}

/// Serves one connection as the server of another Mac: the handshake, then `changed` for
/// `DeviceChanges`, and a book body for each `GetFile`, whose path goes to `asked`.
fn serve_changes(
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

/// The write-back downloads only the changes that it can take: a path that it refuses
/// in any case is never asked for, so the server cannot make this Mac read its bodies.
#[test]
fn the_write_back_downloads_only_the_changes_that_it_takes() {
    let base = tempfile::tempdir().unwrap();
    let mut copy = copy_with(base.path(), false, &[], &[]);
    let server = PathBuf::from("/server/uploads/KOBOeReader");
    copy.server = Some(server.clone());
    let changed: Vec<String> = [
        ".kobo/KoboRoot.tgz",
        ".kobo/Kobo/Kobo eReader.conf",
        "/dev/zero",
        "../outside.epub",
        "Books/New.epub",
    ]
    .iter()
    .map(|path| (*path).to_owned())
    .collect();

    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let (asked_tx, asked_rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { break };
            let changed = changed.clone();
            let asked = asked_tx.clone();
            std::thread::spawn(move || {
                let _ = serve_changes(stream, changed, asked);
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
    copy.write_back(&wired).unwrap();

    let asked: Vec<PathBuf> = asked_rx.try_iter().collect();
    assert_eq!(asked, vec![server.join("Books/New.epub")]);
    assert_eq!(
        fs::read(copy.mount.join("Books/New.epub")).unwrap(),
        b"a book"
    );
    assert!(!copy.mount.join(".kobo/KoboRoot.tgz").exists());
}
