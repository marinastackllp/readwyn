use super::*;

use std::sync::mpsc;

use crate::files::FileCache;
use ryn_core::config::Paths;
use ryn_core::{MemorySecrets, Services};
use ryn_store::StepClock;

fn s38_clock() -> Arc<StepClock> {
    StepClock::at(1_800_000_000_000, 1000)
}

fn s38_core(paths: &Paths) -> Arc<Core> {
    let http = Arc::new(ryn_http::FakeHttp::new());
    Arc::new(
        Core::new(
            paths.clone(),
            Services {
                clock: s38_clock(),
                secrets: Arc::new(MemorySecrets::default()),
                http: http.clone(),
                metadata_sources: Vec::new(),
                sync_services: ryn_core::default_sync_services(
                    http,
                    ryn_sync::DeveloperKey {
                        key: "k".into(),
                        secret: "s".into(),
                    },
                ),
                dictionaries: ryn_dict::Dictionaries::default(),
                speaker: Arc::new(ryn_speech::Silent),
            },
        )
        .unwrap(),
    )
}

#[test]
fn sec_restored_server_id_keeps_the_file_cache_inside_the_cache_folder() {
    let dir = tempfile::Builder::new()
        .prefix(&format!(
            "ryn-sec-s38-4-{}-restored-server-id-",
            std::process::id()
        ))
        .tempdir_in(std::env::temp_dir())
        .unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    let core = s38_core(&paths);

    // The server ID that a hostile server sent in its greeting: an absolute folder.
    let victim = dir.path().join("victim");
    fs::create_dir_all(&victim).unwrap();
    let server_id = victim.to_string_lossy().into_owned();

    let file = ConnectionFile {
        target: Target::AnotherMac {
            // A port where nothing listens: a call that goes out fails at once.
            address: "127.0.0.1:1".into(),
        },
        server_id: Some(server_id.clone()),
        server_name: Some("Hostile".into()),
        level: Some(Level::Reading),
        waiting: None,
    };
    fs::create_dir_all(&paths.app_support).unwrap();
    fs::write(
        paths.app_support.join("connection.json"),
        serde_json::to_vec_pretty(&file).unwrap(),
    )
    .unwrap();
    let secrets = Arc::new(MemorySecrets::default());
    secrets
        .set(
            &secret_name(&server_id),
            &serde_json::to_string(&KeyItem {
                mac: key_value(&HybridKey::generate()),
                server: Pinned {
                    key: HybridKey::generate().public(),
                    name: "Hostile".into(),
                },
            })
            .unwrap(),
        )
        .unwrap();

    // A file at the place where a cache in the victim folder keeps the copy of
    // `server_path`.
    let server_path = PathBuf::from("/srv/library/books/ab/abcdef.epub");
    let planted = FileCache::new(victim.join("files")).local(&server_path);
    fs::create_dir_all(planted.parent().unwrap()).unwrap();
    fs::write(&planted, b"planted").unwrap();

    let lock = LibraryLock::try_take(&paths.app_support).unwrap().unwrap();
    let server = Server::with_lock(core.clone(), s38_clock(), lock, "Mac A".into()).unwrap();
    let client = Client::new(
        core.clone(),
        Host::InProcess(server),
        Identity {
            mac_id: core.device_id().to_owned(),
            mac_name: "Mac A".into(),
        },
        secrets,
        Arc::new(NoAgent),
    );

    // A refusal to restore such a server is safe too: then nothing reaches the cache.
    let Some(wired) = client.remote_wired() else {
        return;
    };
    let (send, receive) = mpsc::channel();
    let fetch_path = server_path.clone();
    std::thread::spawn(move || {
        let _ = send.send(wired.fetch(&fetch_path));
    });
    let remote_root = paths.cache_root.join("Remote");
    match receive.recv_timeout(Duration::from_secs(10)) {
        Ok(Ok(local)) => {
            assert!(
                local.starts_with(&remote_root) && local != planted,
                "the server ID {server_id:?} put the file cache outside {remote_root:?}: \
                 the copy of {server_path:?} is {local:?}"
            );
        }
        // The copy is not in the victim folder, and the call to the server failed.
        Ok(Err(_)) => {}
        // The copy is not in the victim folder, and the call to the server waits.
        Err(_) => {}
    }
}
