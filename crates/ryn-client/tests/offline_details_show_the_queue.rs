//! A note that the user changes in the book screen while the other Mac is away shows at
//! once: the details that this Mac keeps for the book show the changes of the queue.
//!
//! Two Macs in one process, as in `tests/two_macs.rs`: Mac A holds the library, and Mac B
//! pairs with it over TCP on 127.0.0.1.

use std::path::PathBuf;
use std::sync::Arc;

use ryn_api::calls::*;
use ryn_api::{BookQuery, HighlightChange, HighlightColor, Level, LinkState, NewHighlight};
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

fn core(paths: &Paths, http: &Arc<ryn_http::FakeHttp>) -> Arc<Core> {
    let http = http.clone();
    Arc::new(
        Core::new(
            paths.clone(),
            Services {
                clock: StepClock::at(1_800_000_000_000, 1000),
                secrets: Arc::new(MemorySecrets::default()),
                http: http.clone(),
                metadata_sources: Vec::new(),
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

    fn pair_with(&self, other: &Mac, level: Level) {
        let code = other.client.new_pairing_code(level).unwrap();
        self.client.connect_to(&other.address()).unwrap();
        let connection = self.client.pair_with_code(&code.code).unwrap();
        assert_eq!(connection.state, LinkState::Connected, "{connection:?}");
    }
}

#[test]
fn the_kept_details_show_a_queued_note() {
    let a = Mac::new("Sid's iMac");
    let b = Mac::new("Sid's MacBook");
    let root: PathBuf = a.paths.home.join("Calibre Library");
    ryn_fixtures::calibre::write_standard_library(&root);
    let library = a.client.import_calibre(None).unwrap().library.id;
    let book = a
        .client
        .list_books(&library, &BookQuery::default())
        .unwrap()
        .into_iter()
        .find(|r| r.readable)
        .expect("the standard library has a readable book")
        .id;
    b.pair_with(&a, Level::Reading);

    // On the MacBook, while the iMac can be reached: a highlight with a note, and the
    // book screen shows it.
    let made = (0..64)
        .find_map(|chapter| {
            b.client
                .create_highlight(
                    &library,
                    book,
                    &NewHighlight {
                        chapter,
                        start: 0,
                        end: 20,
                        color: HighlightColor::Yellow,
                        note: Some("First thoughts.".into()),
                    },
                )
                .ok()
        })
        .expect("a chapter with text");
    let shown = b.client.book(&library, book).unwrap();
    assert!(shown.annotations.iter().any(|h| h.id == made.id));

    // The iMac goes away. In the Highlights tab of the book screen, the user rewrites the
    // note and saves: the change waits in the queue.
    a.server.release();
    b.client
        .update_highlight(
            &library,
            book,
            &made.id,
            &HighlightChange::note(Some("Second thoughts, much longer.".into())),
        )
        .expect("the change waits in the queue");
    assert_eq!(b.client.pending_changes().unwrap().highlights, 1);

    // The book screen reloads the highlights after the save (`reload_annotations`
    // calls `Backend::book`).
    let reloaded = b.client.book(&library, book).unwrap();
    let note = reloaded
        .annotations
        .iter()
        .find(|h| h.id == made.id)
        .expect("the highlight")
        .note
        .clone();
    assert_eq!(
        note.as_deref(),
        Some("Second thoughts, much longer."),
        "while the other Mac is away, the book screen shows the old note right after \
         the user saved a new one: the kept details of the book do not take the queued \
         change, so the next edit starts from the old note and writes it over the new one"
    );
}
