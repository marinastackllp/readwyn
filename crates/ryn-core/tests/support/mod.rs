#![allow(dead_code)]

pub mod copies;
pub mod goodreads;
pub mod groups;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use ryn_api::calls::*;
use ryn_api::{
    ApiResult, BookId, Job, JobId, JobState, LibraryId, ListenControl, ListenRequest, ListenStart,
    ListenTurn, SyncChoices, SyncDirection, SyncPreview, SyncReport, Timestamp,
};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_fixtures::kobo::{CalibreDeviceEntry, KoboBook, write_calibre_device_files, write_device};
use ryn_http::FakeHttp;
use ryn_store::Clock;
use ryn_store::StepClock;

pub struct Env {
    pub dir: tempfile::TempDir,
    pub paths: Paths,
    pub http: Arc<FakeHttp>,
    pub secrets: Arc<MemorySecrets>,
    pub dictionaries: ryn_dict::Dictionaries,
    pub core: Core,
}

pub const START: i64 = 1_800_000_000_000;

impl Env {
    /// Windows renames no folder with an open file in it.
    pub fn move_folder(&self, from: &Path, to: &Path) {
        if cfg!(windows) {
            self.core.close_all();
        }
        std::fs::rename(from, to).unwrap();
    }

    pub fn new() -> Env {
        Env::with_dictionaries(ryn_dict::Dictionaries::default())
    }

    pub fn with_dictionaries(dictionaries: ryn_dict::Dictionaries) -> Env {
        let dir = tempfile::tempdir().unwrap();
        let mut paths = Paths::for_home(&dir.path().join("home"));
        paths.mount_roots = vec![dir.path().join("Volumes")];
        std::fs::create_dir_all(&paths.mount_roots[0]).unwrap();
        let http = Arc::new(FakeHttp::new());
        let secrets = Arc::new(MemorySecrets::default());
        let core = Env::core_with_dictionaries(&paths, &http, &secrets, &dictionaries);
        Env {
            dir,
            paths,
            http,
            secrets,
            dictionaries,
            core,
        }
    }

    pub fn core_with(paths: &Paths, http: &Arc<FakeHttp>, secrets: &Arc<MemorySecrets>) -> Core {
        Env::core_with_dictionaries(paths, http, secrets, &ryn_dict::Dictionaries::default())
    }

    pub fn with_clock(clock: Arc<dyn Clock>) -> Env {
        let mut env = Env::new();
        env.core = Env::core_with_clock(
            &env.paths,
            &env.http,
            &env.secrets,
            &env.dictionaries,
            clock,
        );
        env
    }

    pub fn core_with_dictionaries(
        paths: &Paths,
        http: &Arc<FakeHttp>,
        secrets: &Arc<MemorySecrets>,
        dictionaries: &ryn_dict::Dictionaries,
    ) -> Core {
        Env::core_with_clock(
            paths,
            http,
            secrets,
            dictionaries,
            StepClock::at(START, 1000),
        )
    }

    pub fn core_with_clock(
        paths: &Paths,
        http: &Arc<FakeHttp>,
        secrets: &Arc<MemorySecrets>,
        dictionaries: &ryn_dict::Dictionaries,
        clock: Arc<dyn Clock>,
    ) -> Core {
        // The integration tests do not compile the crate with `cfg(test)`, so they start the
        // deadlock check here.
        ryn_test_rules::deadlock::start();
        Core::new(
            paths.clone(),
            Services {
                clock,
                secrets: secrets.clone(),
                http: http.clone(),
                metadata_sources: ryn_core::default_metadata_sources(http.clone(), None),
                sync_services: ryn_core::default_sync_services(
                    http.clone(),
                    ryn_sync::DeveloperKey {
                        key: "test-key".into(),
                        secret: "test-secret".into(),
                    },
                ),
                dictionaries: dictionaries.clone(),
                speaker: Arc::new(ryn_speech::Silent),
            },
        )
        .unwrap()
    }

    pub fn restart(&mut self) {
        self.core =
            Env::core_with_dictionaries(&self.paths, &self.http, &self.secrets, &self.dictionaries);
    }

    pub fn home(&self) -> PathBuf {
        self.paths.home.clone()
    }

    pub fn calibre_library(&self) -> PathBuf {
        let root = self.home().join("Calibre Library");
        ryn_fixtures::calibre::write_standard_library(&root);
        root
    }

    pub fn imported(&self) -> LibraryId {
        self.calibre_library();
        self.core.import_calibre(None).unwrap().library.id
    }

    /// The import of only some books of the standard library is much cheaper than the whole import.
    pub fn imported_books(&self, books: &[BookId]) -> LibraryId {
        self.calibre_books(books);
        self.core.import_calibre(None).unwrap().library.id
    }

    pub fn calibre_books(&self, books: &[BookId]) -> PathBuf {
        let root = self.home().join("Calibre Library");
        write_calibre_books(&root, books);
        root
    }

    pub fn file(&self, name: &str, bytes: &[u8]) -> PathBuf {
        let path = self.dir.path().join("incoming").join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, bytes).unwrap();
        path
    }

    pub fn kobo(&self) -> PathBuf {
        self.paths.mount_roots[0].join("KOBOeReader")
    }

    pub fn kobo_db(&self) -> rusqlite::Connection {
        rusqlite::Connection::open(self.kobo().join(".kobo/KoboReader.sqlite")).unwrap()
    }

    pub fn kobo_with_dune(&self, dune_path: &str, books: &[KoboBook]) {
        write_device(&self.kobo(), books);
        let entry = CalibreDeviceEntry {
            lpath: dune_path.into(),
            uuid: Some("00000000-0000-4000-8000-000000000001".into()),
            application_id: Some(1),
            title: "Dune".into(),
            authors: vec![],
        };
        write_calibre_device_files(&self.kobo(), "main", &[entry]);
    }

    pub fn kindle(&self) -> PathBuf {
        self.paths.mount_roots[0].join("Kindle")
    }

    pub fn only_shelves(&self, lib: &LibraryId, book: BookId, shelves: &[&str]) {
        for old in self.core.book(lib, book).unwrap().row.shelves {
            self.core.set_shelf(lib, book, &old, false).unwrap();
        }
        for shelf in shelves {
            self.core.set_shelf(lib, book, shelf, true).unwrap();
        }
    }

    pub fn preview(&self, lib: &LibraryId, direction: SyncDirection) -> SyncPreview {
        self.core
            .preview_device_sync(lib, &self.kobo(), direction)
            .unwrap()
    }

    pub fn sync_at(&self, lib: &LibraryId, mount: &Path, direction: SyncDirection) -> SyncReport {
        self.sync_with(lib, mount, direction, true)
    }

    pub fn sync_with(
        &self,
        lib: &LibraryId,
        mount: &Path,
        direction: SyncDirection,
        merge: bool,
    ) -> SyncReport {
        let preview = self
            .core
            .preview_device_sync(lib, mount, direction)
            .unwrap();
        self.core
            .apply_device_sync(
                lib,
                preview.id,
                &SyncChoices {
                    merge,
                    unchecked: Vec::new(),
                },
            )
            .unwrap()
    }

    pub fn sync_replacing(&self, lib: &LibraryId) -> SyncReport {
        self.sync_with(lib, &self.kobo(), SyncDirection::FromDevice, false)
    }

    pub fn sync(&self, lib: &LibraryId, direction: SyncDirection) -> SyncReport {
        self.sync_at(lib, &self.kobo(), direction)
    }
}

pub fn write_calibre_books(root: &Path, books: &[BookId]) {
    let ids: Vec<u64> = books.iter().map(|b| b.0).collect();
    ryn_fixtures::calibre::write_standard_books(root, &ids);
}

pub fn job_when(core: &dyn Backend, id: JobId, what: &str, ready: impl Fn(&Job) -> bool) -> Job {
    let began = Instant::now();
    loop {
        let jobs = core.jobs().unwrap();
        let job = jobs.into_iter().find(|job| job.id == id);
        let job = job.expect("the job is listed");
        if ready(&job) {
            return job;
        }
        assert!(began.elapsed() < Duration::from_secs(60), "{what}: {job:?}");
        std::thread::sleep(Duration::from_millis(1));
    }
}

pub fn ended_job(core: &dyn Backend, id: JobId) -> Job {
    job_when(core, id, "the job did not finish", |job| {
        job.state != JobState::Running
    })
}

pub fn data_folder(core: &dyn Backend, library: &LibraryId) -> PathBuf {
    let libraries = core.libraries().unwrap();
    let library = libraries.into_iter().find(|one| one.id == *library);
    library.expect("the library is listed").data_folder
}

pub fn log_text(core: &dyn Backend, library: &LibraryId) -> String {
    let mut text = String::new();
    let mut stack = vec![data_folder(core, library).join("log")];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else {
                text.push_str(&std::fs::read_to_string(&path).unwrap());
            }
        }
    }
    text
}

pub fn copy_folder(from: &Path, to: &Path) {
    copy_folder_without(from, to, &|_| false);
}

pub fn copy_folder_without(from: &Path, to: &Path, is_left_out: &dyn Fn(&str) -> bool) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        if is_left_out(&entry.file_name().to_string_lossy()) {
            continue;
        }
        let to = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_folder_without(&entry.path(), &to, is_left_out);
        } else {
            std::fs::copy(entry.path(), to).unwrap();
        }
    }
}

pub fn record_count(data_folder: &Path) -> usize {
    let mut count = 0;
    let mut stack = vec![data_folder.join("log")];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else {
                count += std::fs::read_to_string(&path).unwrap().lines().count();
            }
        }
    }
    count
}

/// Restart the core after this call: it must not hold the library open for a write in between.
pub fn write_records(data_folder: &Path, ts: Timestamp, events: &[ryn_store::Event]) {
    let log = data_folder.join("log");
    std::fs::create_dir_all(&log).unwrap();
    let segments = ryn_store::log::read_all(&log).unwrap();
    let last_seq = segments
        .iter()
        .flat_map(|s| &s.records)
        .map(|r| r.seq)
        .max()
        .unwrap_or(0);
    let last_segment = segments
        .iter()
        .filter_map(|s| s.name.trim_end_matches(".jsonl").parse::<u64>().ok())
        .max()
        .unwrap_or(0);
    let lines: String = events
        .iter()
        .zip(last_seq + 1..)
        .map(|(event, seq)| ryn_store::log::encode_line(seq, ts, "owner-1", event))
        .collect();
    let path = log.join(format!("{:06}.jsonl", last_segment + 1));
    assert!(!path.exists(), "{} exists", path.display());
    std::fs::write(path, lines).unwrap();
}

pub struct OpenLibraryBook<'a> {
    pub isbn: &'a str,
    pub pages: Option<u32>,
    pub cover: Option<u64>,
    pub description: &'a str,
    pub subjects: &'a [&'a str],
}

impl Env {
    pub fn on_open_library(&self, book: &OpenLibraryBook) {
        let edition = serde_json::json!({
            "key": "/books/OL1M",
            "isbn_13": [book.isbn],
            "number_of_pages": book.pages,
            "covers": book.cover.into_iter().collect::<Vec<_>>(),
            "works": [{ "key": "/works/OL1W" }],
        });
        let work = serde_json::json!({
            "key": "/works/OL1W",
            "description": book.description,
            "subjects": book.subjects,
        });
        self.http.on(
            ryn_http::Method::Get,
            &format!("https://openlibrary.org/isbn/{}.json", book.isbn),
            ryn_http::Response::ok(edition.to_string()),
        );
        self.http.on(
            ryn_http::Method::Get,
            "https://openlibrary.org/works/OL1W.json",
            ryn_http::Response::ok(work.to_string()),
        );
    }

    pub fn every_book_on_google(&self, library: &LibraryId, cover_url: &str) {
        let books = self
            .core
            .list_books(library, &ryn_api::BookQuery::default());
        let volumes: Vec<serde_json::Value> = books
            .unwrap()
            .into_iter()
            .map(|book| {
                serde_json::json!({ "id": "g1", "volumeInfo": {
                    "title": book.title, "imageLinks": { "thumbnail": cover_url }
                } })
            })
            .collect();
        self.http.on(
            ryn_http::Method::Get,
            "https://www.googleapis.com/books/v1/volumes?q=",
            ryn_http::Response::ok(serde_json::json!({ "items": volumes }).to_string()),
        );
    }
}

pub const DUNE_ISBN: &str = "9780441013593";

pub fn entries_but_package(bytes: &[u8]) -> std::collections::BTreeMap<String, Vec<u8>> {
    use std::io::Read;
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut out = std::collections::BTreeMap::new();
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index).unwrap();
        let name = entry.name().to_owned();
        if entry.is_dir() || name.to_ascii_lowercase().ends_with(".opf") {
            continue;
        }
        let mut data = Vec::new();
        entry.read_to_end(&mut data).unwrap();
        out.insert(name, data);
    }
    out
}

impl Env {
    pub fn add_new_file(&self, lib: &LibraryId, name: &str, bytes: &[u8]) -> BookId {
        use ryn_api::health::{AddAction, AddChoice};
        let choice = AddChoice {
            path: self.file(name, bytes),
            action: AddAction::NewBook,
        };
        let report = self.core.add_reviewed(lib, &[choice]).unwrap();
        assert_eq!(report.added.len(), 1, "{report:?}");
        report.added[0]
    }

    pub fn add_new_book(
        &self,
        lib: &LibraryId,
        name: &str,
        spec: &ryn_fixtures::books::BookSpec,
    ) -> BookId {
        self.add_new_file(lib, name, &ryn_fixtures::books::epub(spec))
    }
}

pub const REGULAR: &[u8] = include_bytes!("../../../ryn-ui/assets/fonts/Lexend-Regular.ttf");

pub fn replaced(mut font: Vec<u8>, from: &[u8], to: &[u8]) -> Vec<u8> {
    assert_eq!(from.len(), to.len());
    let mut at = 0;
    while let Some(found) = font[at..].windows(from.len()).position(|w| w == from) {
        font[at + found..at + found + to.len()].copy_from_slice(to);
        at += found + to.len();
    }
    font
}

pub fn utf16(text: &str) -> Vec<u8> {
    text.encode_utf16().flat_map(u16::to_be_bytes).collect()
}

pub fn renamed(family: &str) -> Vec<u8> {
    assert_eq!(family.len(), "Lexend".len());
    let font = replaced(REGULAR.to_vec(), &utf16("Lexend"), &utf16(family));
    replaced(font, b"Lexend", family.as_bytes())
}

/// A new listening, also for a request that listened before.
pub fn listen(core: &Core, request: &ListenRequest) -> ApiResult<ListenStart> {
    core.listen(&ListenRequest {
        listening: ListenTurn::begin().listening,
        ..request.clone()
    })
}

/// A control of the listening that the core has now.
pub fn control(core: &Core, control: &ListenControl) -> ApiResult<()> {
    let turn = ListenTurn::begin();
    let listening = match control {
        ListenControl::Stop => turn.listening,
        _ => core.listen_state()?.listening,
    };
    core.listen_control(ListenTurn { listening, ..turn }, control)
}
