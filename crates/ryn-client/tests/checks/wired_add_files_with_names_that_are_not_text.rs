use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ryn_api::calls::*;
use ryn_api::{ErrorKind, LibraryId};
use ryn_client::Wired;
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_fixtures::books::{BookSpec, epub};
use ryn_server::{LibraryLock, Server, ServerConfig};
use ryn_store::StepClock;

struct App {
    dir: tempfile::TempDir,
    server: Arc<Server>,
    wired: Arc<Wired>,
    library: LibraryId,
}

impl App {
    fn with_background_server() -> App {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::for_home(&dir.path().join("home"));
        ServerConfig {
            enabled: true,
            port: 0,
            ..ServerConfig::default()
        }
        .save(&paths.app_support)
        .unwrap();
        let clock = StepClock::at(1_800_000_000_000, 1000);
        let services = Services {
            clock: clock.clone(),
            secrets: Arc::new(MemorySecrets::default()),
            http: Arc::new(ryn_http::FakeHttp::new()),
            metadata_sources: Vec::new(),
            sync_services: Vec::new(),
            dictionaries: ryn_dict::Dictionaries::default(),
            speaker: Arc::new(ryn_speech::Silent),
        };
        let core = Arc::new(Core::new(paths.clone(), services).unwrap());
        let lock = LibraryLock::try_take(&paths.app_support).unwrap().unwrap();
        let server = Server::with_lock(core.clone(), clock, lock, "Mac A".into()).unwrap();
        server.start().unwrap();
        let identity = ryn_client::Identity {
            mac_id: core.device_id().to_owned(),
            mac_name: "Mac A".into(),
        };
        let wired = ryn_client::running_server(&core, &identity).expect("the server runs");
        let library = wired.libraries().unwrap().remove(0).id;
        App {
            dir,
            server,
            wired,
            library,
        }
    }

    fn book(&self, name: &[u8], title: &str) -> PathBuf {
        let path = self.dir.path().join(OsStr::from_bytes(name));
        std::fs::write(&path, epub(&BookSpec::new(title, "An Author"))).unwrap();
        path
    }

    fn count(&self) -> usize {
        let query = ryn_api::BookQuery::default();
        let rows = self.server.core().list_books(&self.library, &query);
        rows.unwrap().len()
    }
}

#[test]
fn a_book_with_a_latin_1_file_name_is_added_with_the_others() {
    let app = App::with_background_server();
    let good = app.book(b"Middlemarch.epub", "Middlemarch");
    let latin1 = app.book(b"Caf\xE9.epub", "The Cafe");
    let files = [good.clone(), latin1.clone()];
    let report = app.wired.add_books(&app.library, &files).unwrap();
    assert_eq!(report.failed, []);
    assert_eq!(report.added.len(), 2);
    assert_eq!(app.count(), 2);

    let again = app.wired.add_books(&app.library, &files).unwrap();
    let named: Vec<&Path> = again.duplicates.iter().map(|(p, _)| p.as_path()).collect();
    assert_eq!(named, [good.as_path(), latin1.as_path()]);
}

#[test]
fn a_calibre_folder_with_a_latin_1_name_is_not_a_lost_connection() {
    let app = App::with_background_server();
    let folder = app.dir.path().join(OsStr::from_bytes(b"B\xFCcher"));
    let error = app.wired.scan_calibre(Some(folder)).unwrap_err();
    assert_eq!(error.kind, ErrorKind::Invalid, "{}", error.message);
    assert!(error.message.contains("Rename"), "{}", error.message);
    assert!(app.wired.libraries().is_ok(), "the connection works");
}
