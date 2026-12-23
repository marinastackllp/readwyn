#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

#[test]
fn sec_a_long_app_folder_puts_the_socket_where_other_users_cannot_write() {
    let app = PathBuf::from(format!(
        "/Users/{}/Library/Application Support/readwyn",
        "u".repeat(60)
    ));
    assert!(app.join("server.sock").as_os_str().len() >= 100);

    let path =
        ryn_server::server::socket_path_in(&app, None, &ryn_server::server::user_socket_folder());
    assert!(
        path.as_os_str().len() < 104,
        "the socket path must stay shorter than 104 bytes: {path:?}"
    );

    let parent = path.parent().unwrap_or(Path::new("/"));
    if let Ok(meta) = std::fs::metadata(parent) {
        let mode = meta.permissions().mode();
        assert_eq!(
            mode & 0o002,
            0,
            "the socket {path:?} is in {parent:?} (mode {mode:o}), which every local user \
             can write into: another user can take the name of the socket first"
        );
    }
}
