use ryn_core::config::Paths;
use ryn_core::{MemorySecrets, Services};
use ryn_server::Peer;
use ryn_store::StepClock;

use super::*;
use crate::NoAgent;

fn core(paths: &Paths) -> Arc<Core> {
    let services = Services {
        clock: StepClock::at(1_800_000_000_000, 1000),
        secrets: Arc::new(MemorySecrets::default()),
        http: Arc::new(ryn_http::FakeHttp::new()),
        metadata_sources: Vec::new(),
        sync_services: Vec::new(),
        dictionaries: ryn_dict::Dictionaries::default(),
        speaker: Arc::new(ryn_speech::Silent),
    };
    Arc::new(Core::new(paths.clone(), services).unwrap())
}

#[test]
fn an_app_whose_user_the_background_server_does_not_know_names_the_administrator() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(dir.path());
    let lock = LibraryLock::try_take(&paths.app_support).unwrap().unwrap();
    let clock = StepClock::at(1_800_000_000_000, 1000);
    let server = Server::with_lock(core(&paths), clock, lock, "Mac".into()).unwrap();
    let socket = ryn_server::socket_path(&paths.app_support);
    let listener = std::os::unix::net::UnixListener::bind(socket).unwrap();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let read = stream.try_clone().unwrap();
            server.serve(read, stream, Peer::Local { same_user: false });
        }
    });
    let identity = Identity {
        mac_id: "mac".into(),
        mac_name: "Mac".into(),
    };

    let host = host_within(
        &core(&paths),
        &identity,
        &NoAgent,
        Duration::from_millis(300),
    );

    let error = host.err().unwrap();
    assert!(error.message.contains("administrator"), "{}", error.message);
}
