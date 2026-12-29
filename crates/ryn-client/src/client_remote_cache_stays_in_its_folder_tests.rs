use super::*;

use std::path::Component;

use ryn_core::MemorySecrets;
use ryn_core::config::Paths;

#[test]
fn sec_remote_cache_stays_inside_the_cache_folder_for_any_server_id() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    let client = fake::client(&fake::core(&paths), Arc::new(MemorySecrets::default()));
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
