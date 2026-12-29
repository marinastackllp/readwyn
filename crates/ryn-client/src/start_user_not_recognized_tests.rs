use ryn_core::config::Paths;
use ryn_server::Peer;

use super::*;
use crate::NoAgent;
use crate::client::fake;

#[test]
fn an_app_whose_user_the_background_server_does_not_know_names_the_administrator() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(dir.path());
    let server = fake::server(&fake::core(&paths), "Mac");
    let socket = ryn_server::socket_path(&paths.app_support);
    let listener = std::os::unix::net::UnixListener::bind(socket).unwrap();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let read = stream.try_clone().unwrap();
            server.serve(read, stream, Peer::Local { same_user: false });
        }
    });
    let identity = crate::conn::fake::identity();

    let host = host_within(
        &fake::core(&paths),
        &identity,
        &NoAgent,
        Duration::from_millis(300),
    );

    let error = host.err().unwrap();
    assert!(error.message.contains("administrator"), "{}", error.message);
}
