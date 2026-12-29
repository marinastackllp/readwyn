use super::*;

#[test]
fn on_windows_the_socket_folder_of_a_long_app_folder_is_private() {
    let folder = user_socket_folder();
    assert!(folder.ends_with("readwyn-sockets"), "{folder:?}");
    prepare_socket_folder(&folder).unwrap();
}
