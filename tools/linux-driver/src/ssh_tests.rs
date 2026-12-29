use super::*;

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

#[test]
fn the_socket_of_the_remote_is_the_only_one_that_starts_with_its_name() {
    for (list, expected) in [
        (
            &["github.com-22-git", "box-cbbe15d5", "boxer-1"][..],
            Some("box-cbbe15d5"),
        ),
        (&["github.com-22-git"], None),
        (&["box-1", "box-2"], None),
    ] {
        let found = pick_socket(&names(list), "box");
        assert_eq!(found.as_deref(), expected, "{list:?}");
    }
}

#[test]
fn the_forward_goes_from_the_loopback_of_this_mac() {
    assert_eq!(
        forward_spec(50123, "10.0.0.5", 5900),
        "127.0.0.1:50123:10.0.0.5:5900"
    );
}

#[test]
fn a_port_that_answers_directly_needs_no_forward() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let route = VncRoute::open("no-such-remote", "127.0.0.1", port).unwrap();
    assert_eq!(route.server(), format!("127.0.0.1:{port}"));
}

#[test]
fn a_vm_whose_port_stays_closed_gives_an_error_that_names_the_port() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    let port = client.local_addr().unwrap().port();
    let error = VncRoute::open_within(
        "no-such-remote",
        "127.0.0.1",
        port,
        Duration::from_millis(100),
    )
    .err()
    .unwrap();
    assert!(
        error.contains(&format!("127.0.0.1:{port} does not answer")),
        "{error}"
    );
    assert!(!error.contains("socket"), "{error}");
}

#[test]
fn a_port_that_opens_after_the_first_try_needs_no_forward() {
    let port = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let late = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(50));
        TcpListener::bind(("127.0.0.1", port))
    });
    let route = VncRoute::open("no-such-remote", "127.0.0.1", port);
    let _listener = late.join().unwrap();
    assert_eq!(route.map(|r| r.server()), Ok(format!("127.0.0.1:{port}")));
}

#[test]
fn without_a_direct_route_and_a_forward_the_error_names_the_address() {
    let error = VncRoute::open("no-such-remote", "256.0.0.1", 5900)
        .err()
        .unwrap();
    assert!(error.contains("256.0.0.1:5900"), "{error}");
}
