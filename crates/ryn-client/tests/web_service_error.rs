//! An error of a web service on the other Mac (Open Library and Google Books do not answer)
//! is no lost connection to the other Mac: the app does not say "Can’t reach Mac A." while
//! Mac A answers every call.
//!
//! Two Macs in one process, as `crates/ryn-client/tests/two_macs.rs`: Mac A holds the
//! library and has the two metadata sources; the web answers each request of Mac A with
//! HTTP 500. Mac B is paired at the Admin level over TCP on 127.0.0.1.

use std::path::PathBuf;
use std::sync::Arc;

use ryn_api::calls::*;
use ryn_api::{BookId, BookQuery, ErrorKind, Level, LibraryId, LinkState};
use ryn_client::{Client, Host, Identity, NoAgent};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_server::{LibraryLock, Server, ServerConfig};
use ryn_store::StepClock;

struct Mac {
    _dir: tempfile::TempDir,
    paths: Paths,
    server: Arc<Server>,
    client: Client,
    http: Arc<ryn_http::FakeHttp>,
}

/// A core with the metadata sources of the app (Open Library, then Google Books), over
/// the fake web `http`.
fn core(paths: &Paths, http: &Arc<ryn_http::FakeHttp>) -> Arc<Core> {
    let http = http.clone();
    Arc::new(
        Core::new(
            paths.clone(),
            Services {
                clock: StepClock::at(1_800_000_000_000, 1000),
                secrets: Arc::new(MemorySecrets::default()),
                http: http.clone(),
                metadata_sources: ryn_core::default_metadata_sources(http.clone(), None),
                sync_services: ryn_core::default_sync_services(
                    http,
                    ryn_sync::DeveloperKey {
                        key: "k".into(),
                        secret: "s".into(),
                    },
                ),
                dictionaries: ryn_dict::Dictionaries::default(),
                speaker: Arc::new(ryn_speech::Silent),
            },
        )
        .unwrap(),
    )
}

impl Mac {
    fn new(name: &str) -> Mac {
        let dir = tempfile::tempdir().unwrap();
        let mut paths = Paths::for_home(&dir.path().join("home"));
        paths.mount_roots = vec![dir.path().join("Volumes")];
        std::fs::create_dir_all(&paths.mount_roots[0]).unwrap();
        ServerConfig {
            enabled: true,
            port: 0,
            ..ServerConfig::default()
        }
        .save(&paths.app_support)
        .unwrap();
        let http = Arc::new(ryn_http::FakeHttp::new());
        let core = core(&paths, &http);
        let lock = LibraryLock::try_take(&paths.app_support).unwrap().unwrap();
        let server = Server::with_lock(
            core.clone(),
            StepClock::at(1_800_000_000_000, 1000),
            lock,
            name.to_owned(),
        )
        .unwrap();
        server.start().unwrap();
        let secrets = Arc::new(MemorySecrets::default());
        let client = Client::new(
            core.clone(),
            Host::InProcess(server.clone()),
            Identity {
                mac_id: core.device_id().to_owned(),
                mac_name: name.to_owned(),
            },
            secrets,
            Arc::new(NoAgent),
        );
        Mac {
            _dir: dir,
            paths,
            server,
            client,
            http,
        }
    }

    fn address(&self) -> String {
        self.server.tcp_address().unwrap().to_string()
    }

    fn library_with_books(&self) -> (LibraryId, BookId) {
        let root: PathBuf = self.paths.home.join("Calibre Library");
        ryn_fixtures::calibre::write_standard_library(&root);
        let library = self.client.import_calibre(None).unwrap().library.id;
        let book = self
            .client
            .list_books(&library, &BookQuery::default())
            .unwrap()
            .into_iter()
            .next()
            .expect("the standard library has a book")
            .id;
        (library, book)
    }

    fn pair_with(&self, other: &Mac, level: Level) {
        let code = other.client.new_pairing_code(level).unwrap();
        let connection = self.client.connect_to(&other.address()).unwrap();
        assert!(
            matches!(
                connection.state,
                LinkState::NeedsPairing | LinkState::Removed
            ),
            "{connection:?}"
        );
        let connection = self.client.pair_with_code(&code.code).unwrap();
        assert_eq!(connection.state, LinkState::Connected, "{connection:?}");
        assert_eq!(connection.level, Some(level));
    }
}

#[test]
fn a_web_error_on_the_other_mac_is_not_a_lost_connection() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let (library, book) = a.library_with_books();
    b.pair_with(&a, Level::Admin);

    // Open Library and Google Books are down: every request of Mac A gets HTTP 500.
    a.http.on(
        ryn_http::Method::Get,
        "https://",
        ryn_http::Response::new(500, "down"),
    );

    // On Mac B, "Fetch details" on the book screen of a book of Mac A.
    let error = b.client.fetch_metadata(&library, book).unwrap_err();
    // The fetch fails: that is right, the sources did not answer. The error is the error of
    // the sources, not of the connection to Mac A (`ErrorKind::Network`).
    assert_eq!(error.kind, ErrorKind::Other, "{error:?}");

    // Mac A answered the call, and still answers.
    assert!(a.server.holds_libraries());
    assert!(a.client.list_books(&library, &BookQuery::default()).is_ok());

    // The connection of Mac B to Mac A is still up.
    let connection = b.client.connection().unwrap();
    assert_eq!(
        connection.state,
        LinkState::Connected,
        "bug: a failed fetch from the metadata sources on Mac A made Mac B show Mac A as \
         unreachable, with the message {:?}; Mac B now dims the books that are not kept \
         offline and does not open them until its next check",
        connection.message
    );
}

/// The same error kind, on a Mac that shows its own libraries and has no other Mac: a
/// failed "Readwyn â Goodreads" says that "the other Mac" (on Linux "the other
/// computer") cannot be reached, in place of the error of Goodreads.
#[test]
fn a_goodreads_error_does_not_blame_another_mac() {
    let a = Mac::new("Mac A");
    let library = a.client.libraries().unwrap()[0].id.clone();
    // Goodreads is connected, and Goodreads answers HTTP 500.
    a.server
        .core()
        .secrets()
        .set(
            "goodreads.credentials",
            "{\"token\":\"t\",\"secret\":\"s\"}",
        )
        .unwrap();
    a.http.on(
        ryn_http::Method::Get,
        "https://www.goodreads.com",
        ryn_http::Response::new(500, "down"),
    );

    let error = a
        .client
        .preview_service_sync(&library, "goodreads")
        .unwrap_err();

    assert!(
        !error.message.contains("cannot be reached"),
        "bug: the Goodreads error (HTTP 500) became {:?} on a Mac that shows its own \
         libraries and is connected to no other Mac",
        error.message
    );
    // The message gives the words of the app, not the status of the service.
    assert!(error.message.contains("Goodreads"), "{error:?}");
}
