use super::*;
use std::time::{Duration, Instant};

use ryn_api::{BookId, ImportInto, JobState, SyncDirection};
use ryn_core::config::Paths;
use ryn_core::{MemorySecrets, Services};
use ryn_protocol::keys::HybridKey;
use ryn_store::StepClock;

pub(super) const MAC: &str = "mac-b";

/// A server over the libraries of `home`, with Readwyn server on. It does not listen:
/// the tests give the calls to the server as a connection of Mac `MAC` does.
pub(super) fn server(home: &Path) -> Arc<Server> {
    server_with(Paths::for_home(home))
}

/// [`server`] over the folders `paths`.
pub(super) fn server_with(paths: Paths) -> Arc<Server> {
    ServerConfig {
        enabled: true,
        ..ServerConfig::default()
    }
    .save(&paths.app_support)
    .unwrap();
    let clock = StepClock::at(1_800_000_000_000, 1000);
    let core = Arc::new(
        Core::new(
            paths.clone(),
            Services {
                clock: clock.clone(),
                secrets: Arc::new(MemorySecrets::default()),
                http: Arc::new(ryn_http::FakeHttp::new()),
                metadata_sources: Vec::new(),
                sync_services: Vec::new(),
                dictionaries: ryn_dict::Dictionaries::default(),
                speaker: Arc::new(ryn_speech::Silent),
            },
        )
        .unwrap(),
    );
    let lock = LibraryLock::try_take(&paths.app_support).unwrap().unwrap();
    Server::with_lock(core, clock, lock, "Mac A".into()).unwrap()
}

pub(super) fn pair(server: &Server, level: Level) -> Session {
    let key = HybridKey::generate().public();
    let now = server.clock.now();
    let mut macs = server.macs.lock();
    assert_eq!(
        macs.ask(MAC, "Mac B", "192.168.1.31", &key, "1", now),
        crate::macs::Asked::Waits
    );
    macs.answer(MAC, true, level, now).unwrap();
    Session {
        mac: Some(MAC.into()),
        key: Some(key),
    }
}

pub(super) fn call(server: &Arc<Server>, session: &Session, call: Call, body: &[u8]) -> Reply {
    let mut body_read = Body::new(body, body.len() as u64);
    server
        .answer(session, call, &mut body_read, body.len() as u64)
        .0
        .into_reply()
}

/// The wire name of `relative` in the upload folder of Mac `MAC`: a call of the Mac names
/// the file so (`server/wire_names.rs`).
pub(super) fn uploaded(relative: &str) -> PathBuf {
    Path::new("uploads").join(relative)
}

/// The file of this computer that the wire name `wire` of an upload of Mac `MAC` names.
pub(super) fn on_disk(server: &Server, wire: &Path) -> PathBuf {
    server
        .uploads_of(MAC)
        .join(wire.strip_prefix("uploads").unwrap())
}

/// Uploads `bytes` as the file `name` in the upload folder `dir` of Mac `MAC`, and gives
/// the wire name of the file.
pub(super) fn put(
    server: &Arc<Server>,
    session: &Session,
    name: &str,
    dir: &str,
    bytes: &[u8],
) -> PathBuf {
    let call_put = Call::PutFile {
        name: name.into(),
        dir: Some(dir.into()),
        modified: None,
        folder: false,
    };
    match call(server, session, call_put, bytes) {
        Reply::Ok(value) => serde_json::from_value(value).unwrap(),
        other => panic!("the upload failed: {other:?}"),
    }
}

fn space(server: &Server, free: u64, total: u64) {
    server.set_volume_space(move |_| Ok(VolumeSpace { free, total }));
}

pub(super) fn wait_for(done: impl Fn() -> bool) -> bool {
    let deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline {
        if done() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    done()
}

#[test]
fn sec_an_upload_that_leaves_less_than_5_percent_free_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let session = pair(&server, Level::Reading);
    // 1,000,000 bytes, 60,000 free: the reserve is 50,000.
    space(&server, 60_000, 1_000_000);
    let bytes = vec![7u8; 10_001];
    let answer = call(
        &server,
        &session,
        Call::PutFile {
            name: "a.epub".into(),
            dir: Some("d".into()),
            modified: None,
            folder: false,
        },
        &bytes,
    );
    match answer {
        Reply::Err(error) => {
            assert_eq!(error.message, "Mac A is almost out of space.");
        }
        other => panic!("an upload into the reserve was stored: {other:?}"),
    }
    assert!(!server.uploads_of(MAC).join("d").join("a.epub").exists());
    // An upload that leaves exactly the reserve is stored.
    let path = put(&server, &session, "a.epub", "d", &bytes[..10_000]);
    assert_eq!(fs::read(on_disk(&server, &path)).unwrap().len(), 10_000);
}

#[test]
fn sec_an_upload_larger_than_the_free_space_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let session = pair(&server, Level::Reading);
    // A volume without a reserve to speak of: the upload is larger than the free space.
    space(&server, 100, 100);
    let answer = call(
        &server,
        &session,
        Call::PutFile {
            name: "a.epub".into(),
            dir: Some("d".into()),
            modified: None,
            folder: false,
        },
        &[1u8; 101],
    );
    assert!(
        matches!(&answer, Reply::Err(e) if e.message == "Mac A is almost out of space."),
        "{answer:?}"
    );
}

#[test]
fn sec_the_free_space_comes_from_the_volume_of_the_caches() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let asked = Arc::new(Mutex::new(Vec::new()));
    server.set_volume_space({
        let asked = asked.clone();
        move |path| {
            asked.lock().push(path.to_owned());
            Ok(VolumeSpace {
                free: 1 << 30,
                total: 1 << 31,
            })
        }
    });
    let session = pair(&server, Level::Reading);
    put(&server, &session, "a.epub", "d", b"PK");
    assert_eq!(*asked.lock(), [server.core.paths().cache_root.clone()]);
}

#[test]
fn sec_the_volume_space_of_a_real_folder_is_known() {
    let dir = tempfile::tempdir().unwrap();
    let space = volume_space(dir.path()).unwrap();
    assert!(space.total > 0);
    assert!(space.free <= space.total);
}

#[test]
fn sec_the_last_connection_of_a_mac_removes_its_uploads() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let session = pair(&server, Level::Reading);
    let now = server.clock.now();
    server.macs.lock().connected(MAC, now);
    server.macs.lock().connected(MAC, now);
    let path = on_disk(&server, &put(&server, &session, "a.epub", "d", b"PK"));
    server.connection_closed(MAC);
    assert!(path.exists(), "one connection of the Mac is still open");
    server.connection_closed(MAC);
    assert!(
        !server.uploads_of(MAC).exists(),
        "the uploads of the Mac stayed after its last connection closed"
    );
}

#[test]
fn sec_add_books_removes_its_upload_folders() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let session = pair(&server, Level::Admin);
    let library = server.core.libraries().unwrap().remove(0).id;
    let book = ryn_fixtures::books::epub(&ryn_fixtures::books::showcase("A Book", "An Author"));
    let first = put(&server, &session, "a.epub", "one", &book);
    let second = put(&server, &session, "b.epub", "two", b"not a book");
    let answer = call(
        &server,
        &session,
        Call::AddBooks {
            library,
            files: vec![first.clone(), second.clone()],
        },
        &[],
    );
    assert!(matches!(answer, Reply::Ok(_)), "{answer:?}");
    assert!(!server.uploads_of(MAC).join("one").exists());
    assert!(!server.uploads_of(MAC).join("two").exists());
}

#[test]
fn sec_an_import_removes_its_upload_folder() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let session = pair(&server, Level::Admin);
    let calibre = dir.path().join("Calibre Library");
    ryn_fixtures::calibre::write_standard_library(&calibre);
    let folder = upload_folder(&server, &session, &calibre, "lib");
    let answer = call(
        &server,
        &session,
        Call::ImportCalibre {
            source: Some(folder.clone()),
        },
        &[],
    );
    assert!(matches!(answer, Reply::Ok(_)), "{answer:?}");
    assert!(
        !on_disk(&server, &folder).exists(),
        "the uploaded calibre library stayed"
    );
}

#[test]
fn sec_an_import_job_removes_its_upload_folder_when_it_ends() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let session = pair(&server, Level::Admin);
    let calibre = dir.path().join("Calibre Library");
    ryn_fixtures::calibre::write_standard_library(&calibre);
    let folder = upload_folder(&server, &session, &calibre, "lib");
    server.core.hold_jobs(true);
    let answer = call(
        &server,
        &session,
        Call::StartImport {
            source: Some(folder.clone()),
            into: ImportInto::NewLibrary("Imported".into()),
            skip: Vec::new(),
        },
        &[],
    );
    assert!(matches!(answer, Reply::Ok(_)), "{answer:?}");
    let folder = on_disk(&server, &folder);
    // The job runs: it reads the folder.
    std::thread::sleep(Duration::from_millis(300));
    assert!(folder.exists(), "the folder went while the import read it");
    // The last connection closes: the folder of the running import stays.
    let now = server.clock.now();
    server.macs.lock().connected(MAC, now);
    server.connection_closed(MAC);
    assert!(folder.exists(), "the folder went while the import read it");
    server.core.hold_jobs(false);
    assert!(
        wait_for(|| server
            .core
            .jobs()
            .unwrap()
            .iter()
            .all(|job| job.state != JobState::Running)),
        "the import did not end"
    );
    assert!(
        wait_for(|| !folder.exists()),
        "the folder of the import stayed after the import ended"
    );
}

/// Uploads each file under `root` into the upload folder `dir` of Mac `MAC`, and gives the
/// wire name of the folder.
pub(super) fn upload_folder(
    server: &Arc<Server>,
    session: &Session,
    root: &Path,
    dir: &str,
) -> PathBuf {
    let mut stack = vec![root.to_owned()];
    while let Some(folder) = stack.pop() {
        for entry in fs::read_dir(&folder).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else {
                let relative = path
                    .strip_prefix(root)
                    .unwrap()
                    .to_string_lossy()
                    .into_owned();
                put(server, session, &relative, dir, &fs::read(&path).unwrap());
            }
        }
    }
    uploaded(dir)
}

#[test]
fn sec_a_device_call_that_only_reads_removes_its_device_copy() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let session = pair(&server, Level::Reading);
    let library = server.core.libraries().unwrap().remove(0).id;
    put(&server, &session, ".kobo/version", "dev", b"x");
    let device = uploaded("dev");
    call(
        &server,
        &session,
        Call::DeviceBooks {
            library: library.clone(),
            device: device.clone(),
        },
        &[],
    );
    assert!(
        !on_disk(&server, &device).exists(),
        "the copy of a device list stayed"
    );
    put(&server, &session, ".kobo/version", "dev2", b"x");
    let device = uploaded("dev2");
    call(
        &server,
        &session,
        Call::SyncCounts {
            library,
            device: device.clone(),
            options: Default::default(),
        },
        &[],
    );
    assert!(
        !on_disk(&server, &device).exists(),
        "the copy of the sync counts stayed"
    );
}

#[test]
fn sec_a_device_sync_keeps_its_copy_for_the_write_back_until_the_next_sync() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let session = pair(&server, Level::Reading);
    let library = server.core.libraries().unwrap().remove(0).id;
    let mount = dir.path().join("KOBOeReader");
    ryn_fixtures::kobo::write_device(&mount, &[]);
    let preview = |folder: &str| {
        let device = upload_folder(&server, &session, &mount, folder);
        let answer = call(
            &server,
            &session,
            Call::PreviewDeviceSync {
                library: library.clone(),
                device: device.clone(),
                direction: SyncDirection::FromDevice,
                options: Default::default(),
            },
            &[],
        );
        assert!(matches!(answer, Reply::Ok(_)), "{answer:?}");
        on_disk(&server, &device)
    };
    let first = preview("one");
    // The apply and the write-back of the Mac read the copy after the preview.
    assert!(first.exists(), "the copy went before the write-back");
    let second = preview("two");
    assert!(!first.exists(), "the copy of the earlier sync stayed");
    assert!(second.exists());
    let now = server.clock.now();
    server.macs.lock().connected(MAC, now);
    server.connection_closed(MAC);
    assert!(!second.exists());
}

#[test]
fn sec_a_failed_device_sync_removes_its_copy() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let session = pair(&server, Level::Reading);
    let library = server.core.libraries().unwrap().remove(0).id;
    // Not a device: the sync fails, so no write-back follows.
    put(&server, &session, "a.txt", "dev", b"x");
    let device = uploaded("dev");
    let answer = call(
        &server,
        &session,
        Call::SendToDevice {
            library,
            books: vec![BookId(1)],
            device: device.clone(),
            options: Default::default(),
        },
        &[],
    );
    assert!(matches!(answer, Reply::Err(_)), "{answer:?}");
    assert!(
        !on_disk(&server, &device).exists(),
        "the copy of a failed sync stayed"
    );
}

#[test]
fn sec_the_uploads_of_another_mac_stay() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let session = pair(&server, Level::Reading);
    let other = server.uploads_of("mac-c").join("d");
    fs::create_dir_all(&other).unwrap();
    fs::write(other.join("a.epub"), b"PK").unwrap();
    let now = server.clock.now();
    server.macs.lock().connected(MAC, now);
    put(&server, &session, "a.epub", "d", b"PK");
    server.connection_closed(MAC);
    assert!(other.join("a.epub").exists());
}
