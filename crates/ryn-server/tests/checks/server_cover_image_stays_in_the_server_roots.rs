use std::net::TcpStream;
use std::sync::Arc;
use std::time::Duration;

use ryn_api::calls::*;
use ryn_api::{BookId, CoverSource, Level, ListenAddress};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_protocol::keys::HybridKey;
use ryn_protocol::wire::{Admission, Call, Reply, read_frame, write_frame};
use ryn_server::client_side;
use ryn_server::{LibraryLock, Server, ServerConfig};
use ryn_store::StepClock;

#[test]
fn sec_cover_image_of_a_paired_mac_reads_no_file_outside_the_server_roots() {
    let dir = tempfile::Builder::new()
        .prefix(&format!(
            "ryn-sec-s20-0-{}-cover-image-outside-",
            std::process::id()
        ))
        .tempdir_in(std::env::temp_dir())
        .unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    ServerConfig {
        enabled: true,
        listen: ListenAddress::ThisMac,
        port: 0,
        ..ServerConfig::default()
    }
    .save(&paths.app_support)
    .unwrap();
    let clock = StepClock::at(1_800_000_000_000, 1000);
    let core = Arc::new(
        Core::new(
            paths.clone(),
            Services {
                clock: clock.clone(),
                secrets: Arc::new(MemorySecrets::default()),
                http: Arc::new(ryn_http::FakeHttp::new()),
                metadata_sources: Vec::new(),
                sync_services: Vec::new(),
                dictionaries: ryn_dict::Dictionaries::default(),
                speaker: Arc::new(ryn_speech::Silent),
            },
        )
        .unwrap(),
    );
    let lock = LibraryLock::try_take(&paths.app_support).unwrap().unwrap();
    let server = Server::with_lock(core, clock, lock, "Mac A".into()).unwrap();
    server.restart_tcp();
    let library = server.core().libraries().unwrap()[0].id.clone();
    let address = server.tcp_address().expect("the server listens");

    // A private image of the owner, outside the home of the server: not under its cache
    // folder, its uploads folder, or the data folder of a library.
    let secret = dir.path().join("outside").join("passport.jpg");
    std::fs::create_dir_all(secret.parent().unwrap()).unwrap();
    let secret_bytes = ryn_fixtures::books::cover_jpeg([200, 10, 10], [10, 10, 200]);
    std::fs::write(&secret, &secret_bytes).unwrap();

    let code = server.new_pairing_code(Level::Admin).unwrap().code;
    let key = HybridKey::generate();
    let stream = TcpStream::connect(address).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    let mac_id = "mac-b";
    let mut stream = client_side::open(stream).unwrap();
    let (_greeting, admission) = client_side::pair_with_code(
        &mut stream,
        &String::from(mac_id),
        &String::from("Mac B"),
        &key,
        &code,
    )
    .unwrap();
    assert_eq!(
        admission,
        Admission::Welcome {
            level: Level::Admin
        }
    );

    // The hostile client sends the path of the server's own file, not an upload.
    let call = Call::CoverImage {
        library,
        book: BookId(1),
        source: CoverSource::File(secret.clone()),
    };
    write_frame(&mut stream, &call, &[]).unwrap();
    let (reply, body) = read_frame::<Reply>(&mut stream).unwrap();
    match reply {
        Reply::Ok(value) => panic!(
            "the server read {} outside its roots and sent it back to a paired Mac: {} \
             bytes in the reply ({} bytes in the file), reply starts {}",
            secret.display(),
            value.to_string().len() + body.len(),
            secret_bytes.len(),
            value.to_string().chars().take(80).collect::<String>()
        ),
        Reply::Err(error) => {
            assert!(
                !error.message.contains(&*secret.to_string_lossy())
                    || error.kind == ryn_api::ErrorKind::Forbidden,
                "the server tried to read {}: {error:?}",
                secret.display()
            );
        }
    }
}
