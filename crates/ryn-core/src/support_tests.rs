use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

use ryn_api::calls::*;
use ryn_api::{BookId, LibraryId};
use ryn_fixtures::books::BookSpec;
use ryn_store::{Clock, SystemClock};

use crate::Core;
use crate::config::Paths;

pub const WAIT: Duration = Duration::from_secs(10);

pub fn core(home: &Path) -> Core {
    core_at(Paths::for_home(home), Arc::new(SystemClock))
}

pub fn core_at(paths: Paths, clock: Arc<dyn Clock>) -> Core {
    Core::new(
        paths,
        crate::Services {
            clock,
            secrets: Arc::new(crate::MemorySecrets::default()),
            http: Arc::new(ryn_http::FakeHttp::new()),
            metadata_sources: Vec::new(),
            sync_services: Vec::new(),
            dictionaries: ryn_dict::Dictionaries::default(),
            speaker: Arc::new(ryn_speech::Silent),
        },
    )
    .unwrap()
}

pub fn core_with_a_book(
    clock: Arc<dyn Clock>,
    spec: &BookSpec,
) -> (tempfile::TempDir, Core, LibraryId, BookId) {
    let dir = tempfile::tempdir().unwrap();
    let core = core_at(Paths::for_home(&dir.path().join("home")), clock);
    let library = core.ensure_a_library().unwrap().unwrap().id;
    let book = add_epub(&core, dir.path(), &library, spec);
    (dir, core, library, book)
}

pub fn add_epub(core: &Core, dir: &Path, library: &LibraryId, spec: &BookSpec) -> BookId {
    let name = format!("{}.epub", spec.title);
    add_file(core, dir, library, &name, &ryn_fixtures::books::epub(spec))
}

pub fn add_file(core: &Core, dir: &Path, library: &LibraryId, name: &str, bytes: &[u8]) -> BookId {
    let file = dir.join(name);
    std::fs::write(&file, bytes).unwrap();
    let report = core.add_books(library, &[file]).unwrap();
    assert_eq!(report.added.len(), 1, "{name}: {report:?}");
    report.added[0]
}

pub fn write_calibre_books(root: &Path, books: &[BookId]) {
    let ids: Vec<u64> = books.iter().map(|b| b.0).collect();
    ryn_fixtures::calibre::write_standard_books(root, &ids);
}

pub fn time_read(core: &Core, library: &LibraryId, book: BookId) -> u64 {
    let detail = core.book(library, book).unwrap();
    detail.time_spent_seconds.unwrap_or(0)
}

/// Keep the sender in the scope of the threads: a failed assertion then drops it, and the paused
/// open ends.
pub fn pause_first_open(core: &Core, paused: &LibraryId) -> (mpsc::Receiver<()>, mpsc::Sender<()>) {
    let (entered_tx, entered_rx) = mpsc::channel();
    let (gate_tx, gate_rx) = mpsc::channel::<()>();
    let gate = std::sync::Mutex::new(gate_rx);
    let first = AtomicBool::new(true);
    let paused = paused.clone();
    *core.open_pause.lock() = Some(Arc::new(move |id: &LibraryId| {
        if *id == paused && first.swap(false, Ordering::SeqCst) {
            let _ = entered_tx.send(());
            let _ = gate.lock().unwrap().recv();
        }
    }));
    (entered_rx, gate_tx)
}

pub fn wait_until(what: &str, done: impl Fn() -> bool) {
    let started = Instant::now();
    while !done() {
        assert!(started.elapsed() < WAIT, "{what}");
        std::thread::sleep(Duration::from_millis(1));
    }
}
