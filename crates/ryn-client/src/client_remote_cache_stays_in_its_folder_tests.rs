use super::*;

use std::path::Component;

use ryn_core::config::Paths;
use ryn_core::{MemorySecrets, Services};
use ryn_store::StepClock;

fn s37_clock() -> Arc<StepClock> {
    StepClock::at(1_800_000_000_000, 1000)
}

fn s37_core(paths: &Paths) -> Arc<Core> {
    let http = Arc::new(ryn_http::FakeHttp::new());
    Arc::new(
        Core::new(
            paths.clone(),
            Services {
                clock: s37_clock(),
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
fn sec_remote_cache_stays_inside_the_cache_folder_for_any_server_id() {
    let dir = tempfile::Builder::new()
        .prefix(&format!(
            "ryn-sec-s37-2-{}-remote-cache-",
            std::process::id()
        ))
        .tempdir_in(std::env::temp_dir())
        .unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    let core = s37_core(&paths);
    let lock = LibraryLock::try_take(&paths.app_support).unwrap().unwrap();
    let server = Server::with_lock(core.clone(), s37_clock(), lock, "Mac A".into()).unwrap();
    let client = Client::new(
        core.clone(),
        Host::InProcess(server),
        Identity {
            mac_id: core.device_id().to_owned(),
            mac_name: "Mac A".into(),
        },
        Arc::new(MemorySecrets::default()),
        Arc::new(NoAgent),
    );

    let remote_root = paths.cache_root.join("Remote");
    let outside = dir.path().join("victim").join("Documents");
    let hostile = [
        outside.to_string_lossy().into_owned(),
        "../../../../Documents".to_owned(),
        "..".to_owned(),
        "a/../../b".to_owned(),
    ];
    for server_id in hostile {
        let cache = client.remote_cache(&server_id);
        let inside = cache.strip_prefix(&remote_root).ok().filter(|rest| {
            rest.components()
                .all(|component| matches!(component, Component::Normal(_)))
                && rest.components().count() == 2
        });
        assert!(
            inside.is_some(),
            "the server ID {server_id:?} puts the file cache at {cache:?}, \
             outside one folder of {remote_root:?}"
        );
    }
}
