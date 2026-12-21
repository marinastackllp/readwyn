//! A book "Available offline" opens at the last position that the other Mac stored, and
//! a page turn offline from there keeps the progress of the other Mac.
//!
//! Two Macs in one process, as in `tests/two_macs.rs`: Mac A holds the library, and Mac B
//! pairs with it over TCP on 127.0.0.1.

use std::path::PathBuf;
use std::sync::Arc;

use ryn_api::calls::*;
use ryn_api::{BookId, BookQuery, Level, LibraryId, LinkState, ReadingPosition};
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
}

fn core(paths: &Paths) -> Arc<Core> {
    Arc::new(
        Core::new(
            paths.clone(),
            Services {
                clock: StepClock::at(1_800_000_000_000, 1000),
                secrets: Arc::new(MemorySecrets::default()),
                http: Arc::new(ryn_http::FakeHttp::new()),
                metadata_sources: Vec::new(),
                sync_services: Vec::new(),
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
        let core = core(&paths);
        let lock = LibraryLock::try_take(&paths.app_support).unwrap().unwrap();
        let server = Server::with_lock(
            core.clone(),
            StepClock::at(1_800_000_000_000, 1000),
            lock,
            name.to_owned(),
        )
        .unwrap();
        server.start().unwrap();
        let client = Client::new(
            core.clone(),
            Host::InProcess(server.clone()),
            Identity {
                mac_id: core.device_id().to_owned(),
                mac_name: name.to_owned(),
            },
            Arc::new(MemorySecrets::default()),
            Arc::new(NoAgent),
        );
        Mac {
            _dir: dir,
            paths,
            server,
            client,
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
            .find(|r| r.readable)
            .expect("the standard library has a readable book")
            .id;
        (library, book)
    }

    fn pair_with(&self, other: &Mac, level: Level) {
        let code = other.client.new_pairing_code(level).unwrap();
        self.client.connect_to(&other.address()).unwrap();
        let connection = self.client.pair_with_code(&code.code).unwrap();
        assert_eq!(connection.state, LinkState::Connected, "{connection:?}");
    }
}

/// Mac A runs again on the port of `address`, after `a.server.release()`.
fn restart(a: &Mac, address: &str) -> Arc<Server> {
    let lock = LibraryLock::try_take(&a.paths.app_support)
        .unwrap()
        .unwrap();
    let port = address.rsplit_once(':').unwrap().1.parse().unwrap();
    ServerConfig {
        enabled: true,
        port,
        ..ServerConfig::default()
    }
    .save(&a.paths.app_support)
    .unwrap();
    let again = Server::with_lock(
        a.server.core().clone(),
        StepClock::at(1_900_000_000_000, 1000),
        lock,
        "Mac A".into(),
    )
    .unwrap();
    again.start().unwrap();
    again
}

#[test]
fn a_kept_book_opens_at_its_last_position_and_keeps_the_progress() {
    let a = Mac::new("Sid's iMac");
    let b = Mac::new("Sid's MacBook");
    let (library, book) = a.library_with_books();
    b.pair_with(&a, Level::Reading);

    // On the iMac, the reader reads the book far: the last chapter.
    let reader = a.client.open_reader(&library, book).unwrap();
    let far = ReadingPosition {
        chapter: reader.chapters.last().unwrap().clone(),
        offset: 1,
    };
    a.client.set_reading_position(&library, book, &far).unwrap();
    a.client.close_reader(&library, book).unwrap();
    let before = a
        .server
        .core()
        .book(&library, book)
        .unwrap()
        .row
        .percent_read;
    assert!(
        before.is_some_and(|p| p > 0.0),
        "the iMac stored progress: {before:?}"
    );

    // On the MacBook, the reader makes the book "Available offline" for a trip
    // (`docs/engine/server.md`: the kept book has "its EPUB, its details, and its last position").
    b.client
        .list_books(&library, &BookQuery::default())
        .unwrap();
    b.client
        .set_available_offline(&library, book, true)
        .unwrap();

    // The iMac is away. The MacBook opens the kept book.
    let address = a.address();
    a.server.release();
    let copy = b.client.open_reader(&library, book).unwrap();
    // The reader shows the page where the copy opens and turns one page from it, as the
    // reader of `ryn-view` does: a book without a position opens at its first chapter.
    let turned = match &copy.position {
        Some(p) => ReadingPosition {
            chapter: p.chapter.clone(),
            offset: p.offset + 1,
        },
        None => ReadingPosition {
            chapter: copy.chapters[0].clone(),
            offset: 1,
        },
    };
    b.client
        .set_reading_position(&library, book, &turned)
        .unwrap();
    b.client.close_reader(&library, book).unwrap();

    // The iMac is back: the queue goes there.
    let again = restart(&a, &address);
    assert_eq!(
        b.client.check_connection().unwrap().state,
        LinkState::Connected
    );
    let after = again.core().book(&library, book).unwrap().row.percent_read;
    assert!(
        after.unwrap_or(0.0) >= before.unwrap_or(0.0),
        "the kept copy opened at {:?}, not at the last position of the book ({far:?}); \
         one page turn offline moved the progress stored on the iMac from {before:?} to \
         {after:?}",
        copy.position
    );
}
