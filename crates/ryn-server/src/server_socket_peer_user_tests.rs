use super::*;

#[test]
fn mut_final_the_peer_of_a_socket_of_this_process_is_its_user() {
    let (a, b) = UnixStream::pair().unwrap();
    assert!(ryn_protocol::local::peer_is_this_user(&a));
    assert!(ryn_protocol::local::peer_is_this_user(&b));
}

#[test]
fn mut_final_the_peer_of_a_connection_to_a_listener_is_its_user() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("peer.sock");
    let listener = UnixListener::bind(&path).unwrap();
    let client = UnixStream::connect(&path).unwrap();
    let (server, _) = listener.accept().unwrap();
    assert!(ryn_protocol::local::peer_is_this_user(&server));
    assert!(ryn_protocol::local::peer_is_this_user(&client));
}

#[cfg(windows)]
#[test]
fn on_windows_the_socket_folder_of_a_long_app_folder_is_private() {
    let folder = user_socket_folder();
    assert!(folder.ends_with("readwyn-sockets"), "{folder:?}");
    prepare_socket_folder(&folder).unwrap();
}
