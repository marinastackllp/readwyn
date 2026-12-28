use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use ryn_api::calls::*;
use ryn_api::{
    ApiResult, BookId, BookQuery, Level, LibraryId, LinkState, ReaderSettings, ReadingPosition,
    ReadingStatus,
};
use ryn_client::{Client, Host, Identity, NoAgent};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_server::{LibraryLock, Server, ServerConfig};
use ryn_store::StepClock;
use ryn_view::comic::ComicState;
use ryn_view::open_stores::OpenStores;
use ryn_view::reader::layout::{ChapterLayout, Page};
use ryn_view::reader::model::{KeptFor, ReaderModel};
use ryn_view::reader::place::{LastPlace, PositionRequest, save_position};
use ryn_view::reader::source::Source;
use ryn_view::reader::turn::Direction;
use ryn_view::store_order::StoreTurn;

const WAIT: Duration = Duration::from_secs(30);

pub struct Computer {
    _dir: tempfile::TempDir,
    paths: Paths,
    pub server: Arc<Server>,
    pub client: Client,
}

fn serve(core: &Arc<Core>, paths: &Paths, port: u16) -> Arc<Server> {
    let config = ServerConfig {
        enabled: true,
        port,
        ..ServerConfig::default()
    };
    config.save(&paths.app_support).unwrap();
    let lock = LibraryLock::try_take(&paths.app_support).unwrap().unwrap();
    let clock = StepClock::at(1_800_000_000_000, 1000);
    let server = Server::with_lock(core.clone(), clock, lock, "A computer".into()).unwrap();
    server.start().unwrap();
    server
}

impl Computer {
    pub fn new() -> Computer {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::for_home(&dir.path().join("home"));
        std::fs::create_dir_all(&paths.app_support).unwrap();
        let services = Services {
            clock: StepClock::at(1_800_000_000_000, 1000),
            secrets: Arc::new(MemorySecrets::default()),
            http: Arc::new(ryn_http::FakeHttp::new()),
            metadata_sources: Vec::new(),
            sync_services: Vec::new(),
            dictionaries: ryn_dict::Dictionaries::default(),
            speaker: Arc::new(ryn_speech::Silent),
        };
        let core = Arc::new(Core::new(paths.clone(), services).unwrap());
        let server = serve(&core, &paths, 0);
        let identity = Identity {
            mac_id: core.device_id().to_owned(),
            mac_name: "A computer".into(),
        };
        let client = Client::new(
            core,
            Host::InProcess(server.clone()),
            identity,
            Arc::new(MemorySecrets::default()),
            Arc::new(NoAgent),
        );
        Computer {
            _dir: dir,
            paths,
            server,
            client,
        }
    }

    pub fn add(&self, kind: Kind) -> (LibraryId, BookId) {
        let library = self.client.create_library("Here").unwrap().id;
        let (name, bytes) = match kind {
            Kind::Book => {
                let mut spec = ryn_fixtures::books::BookSpec::new("Harbour", "Ann Author");
                spec.chapters = vec![vec!["The boats came home before the rain.".into()]];
                ("Harbour.epub", ryn_fixtures::books::epub(&spec))
            }
            Kind::Comic => (
                "Panels.cbz",
                ryn_fixtures::books::cbz("Panels", "Ann Author", 4),
            ),
        };
        let file = self.paths.home.join(name);
        std::fs::write(&file, bytes).unwrap();
        let book = self.client.add_books(&library, &[file]).unwrap().added[0];
        (library, book)
    }

    pub fn pair_with(&self, other: &Computer, level: Level) {
        let code = other.client.new_pairing_code(level).unwrap();
        let address = other.server.tcp_address().unwrap().to_string();
        self.client.connect_to(&address).unwrap();
        let connection = self.client.pair_with_code(&code.code).unwrap();
        assert_eq!(connection.state, LinkState::Connected);
    }

    fn data_folder(&self, library: &LibraryId) -> PathBuf {
        let libraries = self.server.core().libraries().unwrap();
        let found = libraries.into_iter().find(|one| one.id == *library);
        found.unwrap().data_folder
    }

    fn offline_queue(&self) -> PathBuf {
        let offline = std::fs::read_dir(self.paths.app_support.join("Offline")).unwrap();
        let mut folders = offline.flatten().map(|entry| entry.path());
        let server = folders.find(|path| path.is_dir()).expect("the other one");
        server.join("queue.jsonl")
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Kind {
    Book,
    Comic,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LibraryOf {
    This,
    Another,
    AnotherAway,
}

enum Open {
    Book(Box<ReaderModel>),
    Comic(Box<ComicState>),
}

impl Open {
    fn book_of(kind: Kind, client: &Client, library: &LibraryId, book: BookId) -> Open {
        let settings = ReaderSettings::default();
        match kind {
            Kind::Book => {
                let opened = client.open_reader(library, book).unwrap();
                let source = Source::Library(library.clone());
                let mut model = ReaderModel::new(source, opened, settings);
                let page = |start| {
                    Arc::new(Page {
                        start,
                        end: start + 10,
                        ..Page::default()
                    })
                };
                let layout = ChapterLayout {
                    pages: [0, 10, 20].map(page).to_vec(),
                    complete: false,
                };
                model.pages.layouts.insert(0, Arc::new(layout));
                Open::Book(Box::new(model))
            }
            Kind::Comic => {
                let comic = client.open_comic(library, book).unwrap();
                let state = ComicState::for_library(library.clone(), comic, settings, false);
                Open::Comic(Box::new(state))
            }
        }
    }

    fn turn_page(&mut self) -> (StoreTurn, PositionRequest) {
        match self {
            Open::Book(model) => {
                model.place.spread.page = 2;
                let request = model.save_position_request().expect("a new place");
                (model.place.order.next(), request)
            }
            Open::Comic(state) => {
                state.go_to(2);
                let save = state.begin_save_position().expect("a new place");
                let request = PositionRequest {
                    library: save.library,
                    book: save.book,
                    position: save.position,
                };
                (state.order.next(), request)
            }
        }
    }

    fn place_at_end(&mut self) -> Option<LastPlace> {
        match self {
            Open::Book(model) => model.place_at_end(),
            Open::Comic(state) => state.place_at_end(),
        }
    }

    fn end_of_app(&mut self, client: &Client) {
        let stores = OpenStores::default();
        if let Some(place) = self.place_at_end() {
            place.begin(&stores);
        }
        stores.run_each(client);
    }
}

pub struct Reading {
    pub here: Computer,
    other: Option<Computer>,
    of: LibraryOf,
    pub library: LibraryId,
    pub book: BookId,
    open: Open,
}

impl Reading {
    pub fn start(kind: Kind, of: LibraryOf) -> Reading {
        let here = Computer::new();
        let other = (of != LibraryOf::This).then(Computer::new);
        let (library, book) = other.as_ref().unwrap_or(&here).add(kind);
        if let Some(other) = &other {
            here.pair_with(other, Level::Reading);
        }
        let query = BookQuery::default();
        here.client.list_books(&library, &query).unwrap();
        let open = Open::book_of(kind, &here.client, &library, book);
        Reading {
            here,
            other,
            of,
            library,
            book,
            open,
        }
    }

    pub fn holder(&self) -> &Computer {
        self.other.as_ref().unwrap_or(&self.here)
    }

    fn stored_place(&self) -> Option<ReadingPosition> {
        let core = self.holder().server.core();
        match self.open {
            Open::Book(_) => core.open_position(&self.library, self.book).unwrap(),
            Open::Comic(_) => core.open_comic(&self.library, self.book).unwrap().position,
        }
    }

    pub fn other_goes_away(&self) -> Option<u16> {
        let other = self.other.as_ref()?;
        (self.of == LibraryOf::AnotherAway).then(|| {
            let port = other.server.tcp_address().unwrap().port();
            other.server.release();
            port
        })
    }

    pub fn come_back(&mut self, port: Option<u16>) {
        if let (Some(port), Some(other)) = (port, &mut self.other) {
            other.server = serve(&other.server.core().clone(), &other.paths, port);
            let connection = self.here.client.check_connection().unwrap();
            assert_eq!(connection.state, LinkState::Connected);
        }
    }

    fn while_no_store_works(&self, act: impl FnOnce()) {
        if self.of == LibraryOf::AnotherAway {
            let queue = self.here.offline_queue();
            std::fs::create_dir(&queue).unwrap();
            act();
            std::fs::remove_dir(&queue).unwrap();
        } else {
            let folder = self.holder().data_folder(&self.library);
            let away: &Path = &folder.with_extension("away");
            std::fs::rename(&folder, away).unwrap();
            act();
            std::fs::rename(away, &folder).unwrap();
        }
    }
}

fn each_reading(check: fn(&str, Reading)) {
    for kind in [Kind::Book, Kind::Comic] {
        for of in [LibraryOf::This, LibraryOf::Another, LibraryOf::AnotherAway] {
            check(&format!("{kind:?}, {of:?}"), Reading::start(kind, of));
        }
    }
}

#[test]
fn the_end_of_the_app_stores_a_place_whose_store_failed_in_each_library() {
    each_reading(|what, mut reading| {
        let port = reading.other_goes_away();
        let (turn, request) = reading.open.turn_page();
        reading.while_no_store_works(|| {
            let stored = turn.store(|| save_position(&reading.here.client, &request));
            assert!(stored.is_err(), "{what}: the store must fail");
        });
        reading.open.end_of_app(&reading.here.client);
        reading.come_back(port);
        assert_eq!(reading.stored_place(), Some(request.position), "{what}");
    });
}

struct Slow<'a> {
    client: &'a Client,
    runs: Sender<()>,
    go: Mutex<Receiver<()>>,
}

impl ryn_api::PartialBackend for Slow<'_> {
    fn set_reading_position(
        &self,
        library: &LibraryId,
        book: BookId,
        position: &ReadingPosition,
    ) -> ApiResult<()> {
        self.runs.send(()).unwrap();
        self.go.lock().unwrap().recv_timeout(WAIT).unwrap();
        self.client.set_reading_position(library, book, position)
    }
}

#[test]
fn the_end_of_the_app_waits_for_the_store_of_a_place_that_runs_in_each_library() {
    each_reading(|what, mut reading| {
        let port = reading.other_goes_away();
        let (turn, request) = reading.open.turn_page();
        let ((runs, running), (go, wait)) = (channel(), channel());
        let (over, is_over) = channel();
        let client = &reading.here.client;
        let slow = Slow {
            client,
            runs,
            go: Mutex::new(wait),
        };
        let open = &mut reading.open;
        std::thread::scope(|scope| {
            scope.spawn(|| turn.store(|| save_position(&slow, &request)).unwrap());
            running.recv_timeout(WAIT).unwrap();
            scope.spawn(move || {
                open.end_of_app(client);
                over.send(()).unwrap();
            });
            let early = is_over.recv_timeout(Duration::from_millis(100));
            go.send(()).unwrap();
            assert!(early.is_err(), "{what}: the end did not wait");
            is_over.recv_timeout(WAIT).unwrap();
        });
        reading.come_back(port);
        assert_eq!(reading.stored_place(), Some(request.position), "{what}");
    });
}

#[test]
fn a_finished_book_stays_at_100_percent_after_a_look_from_its_last_page_and_back() {
    let here = Computer::new();
    let (library, book) = here.add(Kind::Book);
    let client = &here.client;
    let status = Some(ReadingStatus::Read);
    client.set_status(&library, book, status).unwrap();
    let opened = client.open_reader(&library, book).unwrap();
    let length = opened.chapter_lengths[0];
    let source = Source::Library(library.clone());
    let mut model = ReaderModel::new(source, opened, ReaderSettings::default());
    let page = |start, end| {
        Arc::new(Page {
            start,
            end,
            ..Page::default()
        })
    };
    let layout = ChapterLayout {
        pages: vec![page(0, 10), page(10, 20), page(20, length)],
        complete: true,
    };
    model.pages.layouts.insert(0, Arc::new(layout));
    let store = |model: &mut ReaderModel| {
        if let Some(request) = model.save_position_request() {
            save_position(client, &request).unwrap();
        }
        let row = client.book(&library, book).unwrap().row;
        (row.percent_read, row.status)
    };
    for _ in 0..2 {
        let to = model.turn_destination(Direction::Forward, None).unwrap();
        model.begin_turn(to, Direction::Forward, Instant::now());
        model.finish_turn();
    }
    assert_eq!(store(&mut model), (Some(100.0), status));
    for why in [KeptFor::Look, KeptFor::Jump] {
        assert!(model.keep_place(why, 0, 5).back.is_some());
        model.go_to(0, 5);
        store(&mut model);
        model.go_back();
        assert_eq!(store(&mut model), (Some(100.0), status), "{why:?}");
    }
}
