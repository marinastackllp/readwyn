//! `ryn-check` beside the app: the user has a book open in the app while `ryn-check` runs a
//! command for that book through the socket of the app. The reading time of the app goes on
//! (`docs/reading/time.md`, "Where the time comes from").
//!
//! Linux only, as `crates/ryn-app/tests/cli.rs`: the program reads the secrets of the system,
//! and on macOS that is the Keychain of the user, not of the home. The D-Bus address of the
//! test names no bus, so the Secret Service fails at once.

#![cfg(target_os = "linux")]

use std::path::PathBuf;
use std::process::Command;
use std::sync::Arc;

use ryn_api::calls::*;
use ryn_api::{BookId, LibraryId, ReaderBook, ReadingPosition};
use ryn_client::{Client, Host, Identity, NoAgent};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_fixtures::books::{BookSpec, epub};
use ryn_server::{LibraryLock, Server, ServerConfig};
use ryn_store::StepClock;
use serde_json::Value;

/// The app of a home of its own, with one book open in its reader. The clock moves only when
/// the test moves it.
struct App {
    _dir: tempfile::TempDir,
    home: PathBuf,
    clock: Arc<StepClock>,
    client: Client,
    library: LibraryId,
    book: BookId,
    reader: ReaderBook,
}

impl App {
    fn with_an_open_book() -> App {
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path().join("home");
        let mut paths = Paths::for_home(&home);
        paths.mount_roots = vec![dir.path().join("Volumes")];
        std::fs::create_dir_all(&paths.mount_roots[0]).unwrap();
        let config = ServerConfig {
            port: 0,
            ..ServerConfig::default()
        };
        config.save(&paths.app_support).unwrap();
        let clock = StepClock::at(1_800_000_000_000, 1);
        let secrets = Arc::new(MemorySecrets::default());
        let http = Arc::new(ryn_http::FakeHttp::new());
        let services = Services {
            clock: clock.clone(),
            secrets: secrets.clone(),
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
        };
        let core = Arc::new(Core::new(paths.clone(), services).unwrap());
        let lock = LibraryLock::try_take(&paths.app_support).unwrap().unwrap();
        let server = Server::with_lock(core.clone(), clock.clone(), lock, "Mac".into()).unwrap();
        server.start().unwrap();
        let identity = Identity {
            mac_id: core.device_id().to_owned(),
            mac_name: "Mac".into(),
        };
        let client = Client::new(
            core,
            Host::InProcess(server),
            identity,
            secrets,
            Arc::new(NoAgent),
        );

        let mut spec = BookSpec::new("Moby-Dick", "Herman Melville");
        spec.chapters = vec![
            vec!["Call me Ishmael. Some years ago I went to sea.".to_owned()],
            vec!["The Carpet-Bag rested on the floor of the inn.".to_owned()],
        ];
        let file = dir.path().join("moby.epub");
        std::fs::write(&file, epub(&spec)).unwrap();
        let library = client.libraries().unwrap()[0].id.clone();
        let book = client.add_books(&library, &[file]).unwrap().added[0];
        let reader = client.open_reader(&library, book).unwrap();
        App {
            _dir: dir,
            home,
            clock,
            client,
            library,
            book,
            reader,
        }
    }

    /// The user reads a minute, then turns the page to `offset` of the second chapter.
    fn read_a_minute(&self, offset: u32) {
        self.clock.advance(60);
        let position = ReadingPosition {
            chapter: self.reader.chapters[1].clone(),
            offset,
        };
        self.client
            .set_reading_position(&self.library, self.book, &position)
            .unwrap();
    }

    /// The user reads a minute, and closes the book: the time read of the book.
    fn close(&self) -> Option<u64> {
        self.clock.advance(60);
        self.client.close_reader(&self.library, self.book).unwrap();
        let detail = self.client.book(&self.library, self.book).unwrap();
        detail.time_spent_seconds
    }

    /// The answer of `ryn-check ARGS`, as a process of the same user.
    fn check(&self, args: &[&str]) -> Value {
        let output = Command::new(env!("CARGO_BIN_EXE_ryn-check"))
            .args(args)
            .env("HOME", &self.home)
            .env_remove("XDG_DATA_HOME")
            .env_remove("XDG_CACHE_HOME")
            .env_remove("XDG_CONFIG_HOME")
            .env(
                "DBUS_SESSION_BUS_ADDRESS",
                "unix:path=/nonexistent/readwyn-test-bus",
            )
            .output()
            .unwrap();
        assert!(output.status.success(), "{args:?}: {output:?}");
        let answer: Value = serde_json::from_slice(&output.stdout).unwrap();
        answer["ok"].clone()
    }
}

/// `state` reads the place of the open book, with the index of its chapter, and each minute
/// that the user reads before and after it counts.
#[test]
fn the_state_gives_the_place_of_the_open_book_and_its_reading_time_goes_on() {
    let app = App::with_an_open_book();
    app.read_a_minute(4);
    let state = app.check(&["state"]);
    let position = &state["libraries"][0]["books"][0]["position"];
    assert_eq!(position["chapter"], app.reader.chapters[1].as_str());
    assert_eq!(position["offset"], 4);
    assert_eq!(position["chapter_index"], 1);
    app.read_a_minute(8);
    app.read_a_minute(12);
    assert_eq!(app.close(), Some(4 * 60));
}

/// The commands that find a text in the book and mark it, or move the place to it, end no
/// reading of the app.
#[test]
fn a_command_that_marks_a_text_of_the_open_book_ends_no_reading() {
    let id = |app: &App| app.book.0.to_string();
    let app = App::with_an_open_book();
    app.read_a_minute(4);
    let made = app.check(&["highlight", &id(&app)]);
    assert_eq!(made["text"], "Call me Ishmael. Som");
    app.read_a_minute(5);
    let made = app.check(&["highlight-text", &id(&app), "carpet-bag", "blue", "-"]);
    assert_eq!(made["text"], "Carpet-Bag");
    app.read_a_minute(6);
    let made = app.check(&["bookmark", &id(&app), "rested"]);
    assert_eq!(made["position"]["chapter"], app.reader.chapters[1].as_str());
    app.read_a_minute(7);
    let place = app.check(&["position", &id(&app), "floor"]);
    assert_eq!(place["chapter"], app.reader.chapters[1].as_str());
    app.read_a_minute(8);
    assert_eq!(app.close(), Some(6 * 60));
}

/// `open` reads the book as the reader opens it, and ends no reading of the app.
#[test]
fn the_command_open_ends_no_reading() {
    let app = App::with_an_open_book();
    app.read_a_minute(4);
    let opened = app.check(&["open", &app.book.0.to_string()]);
    assert_eq!(opened["position"]["offset"], 4);
    app.read_a_minute(8);
    app.read_a_minute(12);
    assert_eq!(app.close(), Some(4 * 60));
}
