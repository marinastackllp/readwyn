// The mode bits and the length limit of a socket path are of macOS and Linux.
#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

#[test]
fn sec_long_socket_path_is_not_in_a_folder_that_other_users_can_write() {
    // An app folder long enough that `server.sock` in it is 100 bytes or longer, as with
    // a long user name, a long XDG_DATA_HOME, or a long custom HOME.
    let app_support = PathBuf::from(format!(
        "/Users/{}/Library/Application Support/Readwyn",
        "a-user-with-a-long-name-".repeat(4)
    ));
    assert!(app_support.join("server.sock").as_os_str().len() >= 100);

    let socket = ryn_server::socket_path(&app_support);
    assert!(
        socket.as_os_str().len() < 104,
        "the socket path must stay shorter than 104 bytes: {}",
        socket.display()
    );
    let folder = socket
        .parent()
        .expect("the socket path has a folder")
        .to_path_buf();
    let canonical = std::fs::canonicalize(&folder).unwrap_or_else(|_| folder.clone());
    assert!(
        canonical != std::path::Path::new("/tmp")
            && canonical != std::path::Path::new("/private/tmp")
            && canonical != std::path::Path::new("/var/tmp")
            && canonical != std::path::Path::new("/private/var/tmp"),
        "the socket {} is in a shared temporary folder that every local user can write",
        socket.display()
    );
    if let Ok(meta) = std::fs::metadata(&canonical) {
        let mode = meta.permissions().mode();
        assert_eq!(
            mode & 0o022,
            0,
            "the folder {} of the socket is writable by other users (mode {:o})",
            canonical.display(),
            mode & 0o7777
        );
    }
}
