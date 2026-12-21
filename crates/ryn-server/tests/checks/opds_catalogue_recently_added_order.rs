use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::Arc;

use base64::Engine;
use ryn_api::calls::*;
use ryn_api::{LibraryId, ListenAddress};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_fixtures::books::{self, BookSpec};
use ryn_server::{LibraryLock, Server, ServerConfig};
use ryn_store::StepClock;

const ATOM: &str = "http://www.w3.org/2005/Atom";

fn server(home: &std::path::Path) -> (Arc<Server>, LibraryId) {
    let paths = Paths::for_home(home);
    ServerConfig {
        enabled: true,
        listen: ListenAddress::ThisMac,
        port: 0,
        opds: true,
        opds_port: 0,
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
    (server, library)
}

fn get(address: SocketAddr, path: &str, user: &str, password: &str) -> String {
    let mut stream = TcpStream::connect(address).unwrap();
    let token = base64::engine::general_purpose::STANDARD.encode(format!("{user}:{password}"));
    let head = format!(
        "GET {path} HTTP/1.1\r\nHost: {address}\r\nConnection: close\r\n\
         Authorization: Basic {token}\r\n\r\n"
    );
    stream.write_all(head.as_bytes()).unwrap();
    let mut bytes = Vec::new();
    stream.read_to_end(&mut bytes).unwrap();
    let text = String::from_utf8(bytes).unwrap();
    let (head, body) = text.split_once("\r\n\r\n").expect("a head");
    assert!(head.starts_with("HTTP/1.1 200"), "{head}");
    body.to_owned()
}

#[test]
fn mut_recently_added_lists_the_last_added_book_first() {
    let dir = tempfile::tempdir().unwrap();
    let (server, library) = server(&dir.path().join("home"));
    let incoming = dir.path().join("incoming");
    std::fs::create_dir_all(&incoming).unwrap();
    // The order of adding is not the order of the titles, and not its reverse.
    for title in ["Middlemarch", "Zennor", "Abbey"] {
        let path = incoming.join(format!("{title}.epub"));
        std::fs::write(&path, books::epub(&BookSpec::new(title, "George Eliot"))).unwrap();
        let report = server.core().add_books(&library, &[path]).unwrap();
        assert!(report.failed.is_empty(), "{:?}", report.failed);
    }
    let app = server.add_reader_app("KOReader", false).unwrap();
    let address = server.opds_address().expect("the catalogue listens");
    let (user, password) = (app.app.user.as_str(), app.password.as_str());

    let root = get(address, "/opds", user, password);
    let doc = roxmltree::Document::parse(&root).unwrap();
    let href = doc
        .descendants()
        .find(|n| {
            n.has_tag_name((ATOM, "link"))
                && n.attribute("rel") == Some("http://opds-spec.org/sort/new")
        })
        .and_then(|n| n.attribute("href"))
        .expect("a link to Recently added")
        .to_owned();

    let feed = get(address, &href, user, password);
    let doc = roxmltree::Document::parse(&feed).unwrap();
    let titles: Vec<String> = doc
        .root_element()
        .children()
        .filter(|c| c.has_tag_name((ATOM, "entry")))
        .filter_map(|e| {
            e.children()
                .find(|c| c.has_tag_name((ATOM, "title")))
                .and_then(|t| t.text())
                .map(str::to_owned)
        })
        .collect();
    assert_eq!(titles, ["Abbey", "Zennor", "Middlemarch"]);
}
