use super::*;

#[cfg(unix)]
#[test]
fn only_a_socket_of_this_user_can_be_the_server_of_this_mac() {
    let dir = tempfile::tempdir().unwrap();
    let socket = dir.path().join("s.sock");
    let _listener = std::os::unix::net::UnixListener::bind(&socket).unwrap();
    assert!(socket_of_this_user(&socket));

    let plain = dir.path().join("file");
    std::fs::write(&plain, b"not a socket").unwrap();
    assert!(!socket_of_this_user(&plain));
    assert!(!socket_of_this_user(&dir.path().join("missing.sock")));

    // A file of another user (root): the tests do not run as root.
    // SAFETY: geteuid has no preconditions.
    if unsafe { libc::geteuid() } != 0 {
        assert!(!socket_of_this_user(Path::new("/dev/null")));
    }
}

#[test]
fn background_skips_a_socket_that_is_not_of_this_user() {
    let dir = tempfile::tempdir().unwrap();
    let plain = dir.path().join("server.sock");
    std::fs::write(&plain, b"not a socket").unwrap();
    let identity = Identity {
        mac_id: "mac".into(),
        mac_name: "Mac".into(),
    };
    assert!(background(&plain, &identity).is_none());
}
