use std::sync::mpsc;
use std::time::Duration;

use super::server_upload_space_and_cleanup_tests::server;
use super::*;

fn sharing(home: &Path) -> Arc<Server> {
    let server = server(home);
    let mut config = server.config.lock();
    config.enabled = true;
    config.port = 0;
    config.opds = true;
    config.opds_port = 0;
    drop(config);
    server.start().unwrap();
    server
}

fn closed_address() -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.local_addr().unwrap()
}

fn lose_address(listening: &Mutex<Option<Listening>>) {
    let mut listening = listening.lock();
    let listening = listening.as_mut().expect("a listener");
    listening.wake = WakeAddress::Tcp(closed_address());
}

fn assert_ends(what: impl FnOnce() + Send + 'static) {
    let (done, ended) = mpsc::channel();
    thread::spawn(move || {
        what();
        let _ = done.send(());
    });
    ended
        .recv_timeout(Duration::from_secs(5))
        .expect("the stop waits for a listener that nothing wakes");
}

#[test]
fn the_server_turns_off_after_its_address_left_the_computer() {
    let dir = tempfile::tempdir().unwrap();
    let server = sharing(&dir.path().join("home"));
    lose_address(&server.tcp);
    let off = server.clone();
    assert_ends(move || off.save_enabled(false).unwrap());
    assert_eq!(server.tcp_address(), None);
}

#[test]
fn the_catalogue_stops_after_its_address_left_the_computer() {
    let dir = tempfile::tempdir().unwrap();
    let server = sharing(&dir.path().join("home"));
    lose_address(&server.opds);
    let off = server.clone();
    assert_ends(move || off.set_reader_app_sharing(false).unwrap());
    assert_eq!(server.opds_address(), None);
}

#[test]
fn the_server_stops_after_its_socket_file_is_gone() {
    let dir = tempfile::tempdir().unwrap();
    let server = sharing(&dir.path().join("home"));
    fs::remove_file(socket_path(&server.app_support)).unwrap();
    let stopped = server.clone();
    assert_ends(move || stopped.stop());
}
