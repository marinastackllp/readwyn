use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use ryn_api::calls::*;
use ryn_api::{ErrorKind, Level, ListenAddress};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_fixtures::books::{self, BookSpec};
use ryn_protocol::keys::HybridKey;
use ryn_protocol::wire::{Admission, Call, Reply, read_frame, write_frame};
use ryn_server::client_side;
use ryn_server::{LibraryLock, Server, ServerConfig};
use ryn_store::StepClock;

fn files_with_suffix(dir: &Path, suffix: &str, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            files_with_suffix(&path, suffix, out);
        } else if path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.ends_with(suffix))
        {
            out.push(path);
        }
    }
}

#[test]
fn sec_guest_get_file_refuses_the_library_cache_and_log() {
    let dir = tempfile::Builder::new()
        .prefix(&format!("ryn-sec-s35-0-{}-", std::process::id()))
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
    let info = server.core().libraries().unwrap()[0].clone();
    let library = info.id.clone();
    let book = dir.path().join("Piranesi.epub");
    std::fs::write(
        &book,
        books::epub(&BookSpec::new("Piranesi", "Susanna Clarke")),
    )
    .unwrap();
    server.core().add_books(&library, &[book]).unwrap();
    let address = server.tcp_address().expect("the server listens");

    let cache = paths.cache_file(&library);
    assert!(
        cache.is_file(),
        "the SQLite cache {} of the library exists",
        cache.display()
    );
    let mut secret_files = vec![cache.clone()];
    let wal = cache.with_file_name("index.db-wal");
    if wal.is_file() {
        secret_files.push(wal);
    }
    let known = secret_files.len();
    files_with_suffix(&info.data_folder, ".jsonl", &mut secret_files);
    assert!(secret_files.len() > known, "the library has a log");

    let code = server.new_pairing_code(Level::Guest).unwrap().code;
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
            level: Level::Guest
        }
    );

    let roots = [
        (cache.parent().unwrap(), format!("cache/{}", library.0)),
        (info.data_folder.as_path(), format!("library/{}", library.0)),
    ];
    let named = secret_files.iter().map(|file| {
        let under = |(root, name): &(&Path, String)| {
            Some(Path::new(name).join(file.strip_prefix(root).ok()?))
        };
        roots.iter().find_map(under).unwrap()
    });
    let named: Vec<PathBuf> = named.collect();
    for path in secret_files.iter().chain(&named) {
        write_frame(&mut stream, &Call::GetFile { path: path.clone() }, &[]).unwrap();
        let (reply, bytes) = read_frame::<Reply>(&mut stream).unwrap();
        let Reply::Err(error) = reply else {
            panic!("a Guest Mac got {} bytes of {path:?}", bytes.len());
        };
        assert_eq!(error.kind, ErrorKind::Forbidden, "{path:?}: {error:?}");
        assert_eq!(bytes.len(), 0, "{path:?}");
    }
    drop(stream);
    server.stop();
}
