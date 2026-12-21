use std::net::TcpStream;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use ryn_api::calls::*;
use ryn_api::{AddReport, BookQuery, Level, ListenAddress};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_fixtures::books::{self, BookSpec};
use ryn_protocol::keys::HybridKey;
use ryn_protocol::wire::{Admission, Call, Reply, read_frame, write_frame};
use ryn_server::client_side;
use ryn_server::{LibraryLock, Server, ServerConfig};
use ryn_store::StepClock;

#[test]
fn sec_admin_mac_cannot_download_a_private_pdf_through_add_books() {
    let dir = tempfile::Builder::new()
        .prefix(&format!(
            "ryn-sec-s35-4-{}-admin-add-books-private-pdf-",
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

    // A private PDF of the server user, in the home folder: outside the cache, the
    // uploads, and every library.
    let private = dir
        .path()
        .join("home")
        .join("Documents")
        .join("tax-2025.pdf");
    std::fs::create_dir_all(private.parent().unwrap()).unwrap();
    let secret = books::pdf(&BookSpec::new("Tax return 2025", "The Owner"));
    std::fs::write(&private, &secret).unwrap();

    let code = server.new_pairing_code(Level::Admin).unwrap().code;
    let key = HybridKey::generate();
    let stream = TcpStream::connect(address).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    stream
        .set_write_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    let mac_id = "mac-b-admin";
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

    // GetFile alone refuses the private file: it is outside the roots.
    write_frame(
        &mut stream,
        &Call::GetFile {
            path: private.clone(),
        },
        &[],
    )
    .unwrap();
    let (direct, direct_bytes) = read_frame::<Reply>(&mut stream).unwrap();
    assert!(
        matches!(direct, Reply::Err(_)) && direct_bytes.is_empty(),
        "GetFile gave the private file directly: {direct:?}"
    );

    // Mac B names the private file in AddBooks instead of a file that it uploaded with
    // PutFile.
    write_frame(
        &mut stream,
        &Call::AddBooks {
            library: library.clone(),
            files: vec![private.clone()],
        },
        &[],
    )
    .unwrap();
    let (reply, _) = read_frame::<Reply>(&mut stream).unwrap();
    let added = match reply {
        Reply::Err(_) => Vec::new(),
        Reply::Ok(value) => serde_json::from_value::<AddReport>(value).unwrap().added,
    };

    if let Some(book) = added.first() {
        // Show what the paired Mac gets: the path of the library copy, then its bytes.
        let mut leaked: Vec<u8> = Vec::new();
        write_frame(
            &mut stream,
            &Call::BookFile {
                library: library.clone(),
                book: *book,
            },
            &[],
        )
        .unwrap();
        if let (Reply::Ok(value), _) = read_frame::<Reply>(&mut stream).unwrap()
            && let Ok(path) = serde_json::from_value::<PathBuf>(value)
        {
            write_frame(&mut stream, &Call::GetFile { path }, &[]).unwrap();
            if let (Reply::Ok(_), bytes) = read_frame::<Reply>(&mut stream).unwrap() {
                leaked = bytes;
            }
        }
        panic!(
            "AddBooks of a paired Admin Mac copied {} (outside its upload folder) into the \
             library as book {book:?}; BookFile + GetFile then gave the Mac {} bytes \
             (identical to the private file: {})",
            private.display(),
            leaked.len(),
            leaked == secret
        );
    }

    assert!(
        server
            .core()
            .list_books(&library, &BookQuery::default())
            .map(|rows| rows.is_empty())
            .unwrap_or(true),
        "the library holds a book after a refused AddBooks"
    );
    drop(stream);
    server.stop();
}
