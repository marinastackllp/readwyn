#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

#[test]
fn sec_long_socket_path_is_not_in_a_folder_that_other_users_can_write() {
    for user in ["a-user-with-a-long-name-".repeat(4), "u".repeat(60)] {
        let app = PathBuf::from(format!("/Users/{user}/Library/Application Support/Readwyn"));
        assert!(app.join("server.sock").as_os_str().len() >= 100);

        let of_user = ryn_server::server::user_socket_folder();
        for socket in [
            ryn_server::socket_path(&app),
            ryn_server::server::socket_path_in(&app, None, &of_user),
        ] {
            assert!(socket.as_os_str().len() < 104, "{socket:?}");
            let folder = socket.parent().unwrap();
            let folder = std::fs::canonicalize(folder).unwrap_or_else(|_| folder.to_path_buf());
            for shared in ["/tmp", "/private/tmp", "/var/tmp", "/private/var/tmp"] {
                assert_ne!(folder, Path::new(shared), "{socket:?}");
            }
            if let Ok(meta) = std::fs::metadata(&folder) {
                let mode = meta.permissions().mode();
                assert_eq!(mode & 0o022, 0, "{folder:?} has the mode {mode:o}");
            }
        }
    }
}
