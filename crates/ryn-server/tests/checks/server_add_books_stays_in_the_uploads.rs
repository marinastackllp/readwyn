use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use ryn_api::calls::*;
use ryn_api::{AddReport, ErrorKind, Level, ListenAddress};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_fixtures::books::{self, BookSpec};
use ryn_protocol::keys::HybridKey;
use ryn_protocol::wire::{Admission, Call, Reply, read_frame, write_frame};
use ryn_server::client_side;
use ryn_server::{LibraryLock, Server, ServerConfig};
use ryn_store::StepClock;

#[test]
fn sec_add_books_of_a_paired_mac_refuses_a_path_outside_its_uploads() {
    let dir = tempfile::Builder::new()
        .prefix(&format!("ryn-sec-s20-1-{}-", std::process::id()))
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
    let clock = StepClock::at(1_800_000_000_000, 1);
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

    let book = books::epub(&BookSpec::new("Private Papers", "The Owner"));
    let pdf = books::pdf(&BookSpec::new("Tax return 2025", "The Owner"));
    let documents = dir.path().join("home").join("Documents");
    std::fs::create_dir_all(&documents).unwrap();
    let private = [
        (documents.join("tax-return.epub"), &book),
        (documents.join("tax-2025.pdf"), &pdf),
    ];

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
    let add = |file: &Path| Call::AddBooks {
        library: library.clone(),
        files: vec![file.to_path_buf()],
    };
    for (file, bytes) in &private {
        std::fs::write(file, bytes).unwrap();
        for call in [Call::GetFile { path: file.clone() }, add(file)] {
            let name = format!("{call:?}");
            let (reply, body) = answer(call, &[]);
            let Reply::Err(error) = reply else {
                panic!("{name} answered {reply:?} and {} bytes", body.len());
            };
            assert_eq!(error.kind, ErrorKind::Forbidden, "{name}: {error:?}");
            assert_eq!(body.len(), 0, "{name}");
        }
    }
    assert!(
        server
            .core()
            .list_books(&library, &ryn_api::BookQuery::default())
            .map(|rows| rows.is_empty())
            .unwrap_or(true),
        "the library holds a book after a refused AddBooks"
    );

    let put = Call::PutFile {
        name: "sent.epub".into(),
        dir: None,
        modified: None,
        folder: false,
    };
    let (Reply::Ok(sent), _) = answer(put, &book) else {
        panic!("the Mac cannot send a book");
    };
    let sent: PathBuf = serde_json::from_value(sent).unwrap();
    let (Reply::Ok(report), _) = answer(add(&sent), &[]) else {
        panic!("the Mac cannot add the book that it sent");
    };
    let report: AddReport = serde_json::from_value(report).unwrap();
    assert_eq!(report.added.len(), 1, "{report:?}");
    drop(stream);
    server.stop();
}
