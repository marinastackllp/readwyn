use std::net::TcpStream;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use ryn_api::calls::*;
use ryn_api::{CoverSource, ErrorKind, Level, ListenAddress};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_fixtures::books::{self, BookSpec};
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

    let secret = dir.path().join("outside").join("passport.jpg");
    std::fs::create_dir_all(secret.parent().unwrap()).unwrap();
    let picture = books::cover_jpeg([200, 10, 10], [10, 10, 200]);
    std::fs::write(&secret, &picture).unwrap();
    let file = dir.path().join("Piranesi.epub");
    std::fs::write(
        &file,
        books::epub(&BookSpec::new("Piranesi", "Susanna Clarke")),
    )
    .unwrap();
    let book = server.core().add_books(&library, &[file]).unwrap().added[0];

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

    let mut answer = |call: Call, body: &[u8]| {
        write_frame(&mut stream, &call, body).unwrap();
        read_frame::<Reply>(&mut stream).unwrap()
    };
    let cover = |path: PathBuf| Call::CoverImage {
        library: library.clone(),
        book,
        source: CoverSource::File(path),
    };
    let (reply, body) = answer(cover(secret.clone()), &[]);
    let Reply::Err(error) = reply else {
        panic!("the server sent back a file outside its roots: {reply:?}");
    };
    assert_eq!(error.kind, ErrorKind::Forbidden, "{error:?}");
    assert_eq!(body.len(), 0);

    let put = Call::PutFile {
        name: "passport.jpg".into(),
        dir: None,
        modified: None,
        folder: false,
    };
    let (Reply::Ok(sent), _) = answer(put, &picture) else {
        panic!("the Mac cannot send a picture");
    };
    let (reply, _) = answer(cover(serde_json::from_value(sent).unwrap()), &[]);
    assert!(
        matches!(reply, Reply::Ok(_)),
        "the same picture as an upload: {reply:?}"
    );
}
