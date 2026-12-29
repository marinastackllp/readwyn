use std::path::{Path, PathBuf};
use std::sync::Arc;

use ryn_api::calls::*;
use ryn_api::{
    BookId, HighlightColor, Level, LibraryId, LinkState, NewHighlight, SyncChoices, SyncDirection,
    SyncPreview,
};
use ryn_client::{Client, Host, Identity, NoAgent};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_fixtures::kobo::{KoboBook, write_device};
use ryn_server::{LibraryLock, Server, ServerConfig};
use ryn_store::StepClock;

const PIRANESI: BookId = BookId(7);
const QUOTE: &str = "I keep a list of the statues that I like best, and why.";

struct Mac {
    _dir: tempfile::TempDir,
    paths: Paths,
    server: Arc<Server>,
    client: Client,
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
        let core = Arc::new(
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
        );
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

    fn library_with_books(&self) -> LibraryId {
        let root = self.paths.home.join("Calibre Library");
        ryn_fixtures::calibre::write_standard_library(&root);
        self.client.import_calibre(None).unwrap().library.id
    }

    fn pair_with(&self, other: &Mac, level: Level) {
        let code = other.client.new_pairing_code(level).unwrap();
        let address = other.server.tcp_address().unwrap().to_string();
        let connection = self.client.connect_to(&address).unwrap();
        assert!(
            matches!(
                connection.state,
                LinkState::NeedsPairing | LinkState::Removed
            ),
            "{connection:?}"
        );
        let connection = self.client.pair_with_code(&code.code).unwrap();
        assert_eq!(connection.state, LinkState::Connected, "{connection:?}");
    }

    fn kobo(&self) -> PathBuf {
        self.paths.mount_roots[0].join("KOBOeReader")
    }

    fn preview(&self, library: &LibraryId, direction: SyncDirection) -> SyncPreview {
        self.client
            .preview_device_sync(library, &self.kobo(), direction)
            .unwrap()
    }

    fn kobo_highlights(&self) -> Vec<String> {
        ryn_kobo::detect(&self.paths.mount_roots[0])
            .remove(0)
            .read_annotations()
            .unwrap()
            .into_iter()
            .map(|a| a.text)
            .collect()
    }
}

fn every_change() -> SyncChoices {
    SyncChoices {
        merge: true,
        unchecked: Vec::new(),
    }
}

fn piranesi_on_kobo(mount: &Path) {
    let spec = ryn_fixtures::calibre::standard_books()
        .into_iter()
        .find(|b| b.id == 7)
        .unwrap()
        .spec;
    let mut book = KoboBook::new(
        "Susanna Clarke/Piranesi - Susanna Clarke.kepub.epub",
        "Piranesi",
        "Susanna Clarke",
    );
    book.read_status = 1;
    book.opf_folder = Some("OEBPS".into());
    book.file = Some(ryn_fixtures::books::kepub(&spec, "OEBPS"));
    book.chapters = vec![
        ("text/chapter1.xhtml".into(), Some("The First Hall".into())),
        (
            "text/chapter2.xhtml".into(),
            Some("The Drowned Halls".into()),
        ),
    ];
    write_device(mount, std::slice::from_ref(&book));
}

fn highlight_the_quote(mac: &Mac, library: &LibraryId) {
    let epub = mac.server.core().book_file(library, PIRANESI).unwrap();
    let text = ryn_formats::BookText::open(&epub)
        .unwrap()
        .chapter("OEBPS/text/chapter1.xhtml")
        .unwrap()
        .text();
    let at = text.find(QUOTE).unwrap();
    let start = text[..at].chars().count() as u32;
    let end = start + QUOTE.chars().count() as u32;
    mac.client
        .create_highlight(
            library,
            PIRANESI,
            &NewHighlight {
                chapter: 0,
                start,
                end,
                color: HighlightColor::Green,
                note: None,
            },
        )
        .unwrap();
}

#[test]
fn the_review_of_the_other_direction_applies_on_this_mac() {
    let mac = Mac::new("Mac A");
    let library = mac.library_with_books();
    highlight_the_quote(&mac, &library);
    piranesi_on_kobo(&mac.kobo());

    let to_device = mac.preview(&library, SyncDirection::ToDevice);
    let from_device = mac.preview(&library, SyncDirection::FromDevice);
    let report = mac
        .client
        .apply_device_sync(&library, to_device.id, &every_change())
        .unwrap();
    assert_eq!(report.highlights_added, 1, "{report:?}");
    assert!(mac.kobo_highlights().iter().any(|t| t == QUOTE));
    let error = mac
        .client
        .apply_device_sync(&library, from_device.id, &every_change())
        .unwrap_err();
    assert!(error.message.contains("out of date"), "{error}");
}

#[test]
fn the_review_of_the_other_direction_applies_through_another_mac() {
    let a = Mac::new("Mac A");
    let b = Mac::new("Mac B");
    let library = a.library_with_books();
    highlight_the_quote(&a, &library);
    b.pair_with(&a, Level::Reading);
    piranesi_on_kobo(&b.kobo());
    ryn_kobo::detect(&b.paths.mount_roots[0])
        .remove(0)
        .write_device_id("6f1d2c3b-4a5e-4f60-8b7c-9d0e1f2a3b4c")
        .unwrap();

    let to_device = b.preview(&library, SyncDirection::ToDevice);
    let from_device = b.preview(&library, SyncDirection::FromDevice);
    let report = b
        .client
        .apply_device_sync(&library, to_device.id, &every_change())
        .unwrap();
    assert_eq!(report.highlights_added, 1, "{report:?}");
    assert!(
        b.client
            .apply_device_sync(&library, from_device.id, &every_change())
            .is_err()
    );
    assert!(
        b.kobo_highlights().iter().any(|t| t == QUOTE),
        "{:?}",
        b.kobo_highlights()
    );
}
