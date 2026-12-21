use super::*;

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

#[test]
fn the_socket_of_the_remote_is_the_one_that_starts_with_its_name() {
    let list = names(&["github.com-22-git", "box-cbbe15d5", "boxer-1"]);
    assert_eq!(pick_socket(&list, "box").as_deref(), Some("box-cbbe15d5"));
}

#[test]
fn no_socket_or_two_sockets_give_none() {
    assert_eq!(pick_socket(&names(&["github.com-22-git"]), "box"), None);
    assert_eq!(pick_socket(&names(&["box-1", "box-2"]), "box"), None);
}

#[test]
fn the_forward_goes_from_the_loopback_of_this_mac() {
    assert_eq!(
        forward_spec(50123, "10.0.0.5", 5900),
        "127.0.0.1:50123:10.0.0.5:5900"
    );
}

/// From an instance on the network of the VM, its VNC port answers directly, and the route
/// needs no SSH master connection.
#[test]
fn a_port_that_answers_directly_needs_no_forward() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let route = VncRoute::open("no-such-remote", "127.0.0.1", port).unwrap();
    assert_eq!(route.server(), format!("127.0.0.1:{port}"));
}
