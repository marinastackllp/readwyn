use super::server_upload_space_and_cleanup_tests::{call, pair, server};
use super::*;

fn libraries(server: &Arc<Server>, session: &Session) -> Vec<serde_json::Value> {
    match call(server, session, Call::Libraries, &[]) {
        Reply::Ok(serde_json::Value::Array(libraries)) => libraries,
        other => panic!("the call `libraries` failed: {other:?}"),
    }
}

fn with_a_library() -> (tempfile::TempDir, Arc<Server>) {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    server.core.create_library("Home").unwrap();
    (dir, server)
}

fn assert_no_path(level: Level) {
    let (_dir, server) = with_a_library();
    let mac = pair(&server, level);
    let libraries = libraries(&server, &mac);
    assert!(libraries.iter().any(|library| library["name"] == "Home"));
    for library in &libraries {
        assert_eq!(library.get("data_folder"), None, "{level:?}: {libraries:?}");
    }
}

fn assert_paths(server: &Arc<Server>, libraries: &[serde_json::Value]) {
    let paths: Vec<serde_json::Value> = server
        .core
        .libraries()
        .unwrap()
        .iter()
        .map(|library| library.data_folder.to_string_lossy().into_owned().into())
        .collect();
    let sent: Vec<serde_json::Value> = libraries
        .iter()
        .map(|library| library["data_folder"].clone())
        .collect();
    assert_eq!(sent, paths);
}

#[test]
fn sec_a_mac_below_admin_gets_no_data_folder() {
    for level in [Level::Guest, Level::Reading] {
        assert_no_path(level);
    }
}

#[test]
fn an_admin_mac_and_the_app_of_this_mac_get_the_data_folder() {
    let (_dir, server) = with_a_library();
    let app = Session {
        mac: None,
        key: None,
    };
    for session in [pair(&server, Level::Admin), app] {
        assert_paths(&server, &libraries(&server, &session));
    }
}
