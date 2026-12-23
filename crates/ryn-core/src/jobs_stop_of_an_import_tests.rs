//! "Stop import" and "Stop and Quit" promise that the books that arrived stay. The import
//! ends only after its current book, and a large book takes longer than the app waits for it
//! (`ryn_view::import::quit::STOP_WAIT`): the process then ends inside that book. The next
//! start keeps the new library (`docs/storage.md`, "An import that did not end").

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use ryn_add::import_marks::import_marked;
use ryn_api::calls::*;
use ryn_api::{BookQuery, ImportInto, Job, JobKind, JobState, LibraryId};

use super::Jobs;
use crate::{Core, lock_store};

fn start(home: &Path) -> Core {
    let http = Arc::new(ryn_http::FakeHttp::new());
    let services = crate::Services {
        clock: Arc::new(ryn_store::SystemClock),
        secrets: Arc::new(crate::MemorySecrets::default()),
        http,
        metadata_sources: Vec::new(),
        sync_services: Vec::new(),
        dictionaries: ryn_dict::Dictionaries::default(),
        speaker: Arc::new(ryn_speech::Silent),
    };
    Core::new(crate::config::Paths::for_home(home), services).unwrap()
}

fn calibre(home: &Path) -> PathBuf {
    let source = home.join("Calibre Library");
    ryn_fixtures::calibre::write_standard_library(&source);
    source
}

/// The first job of the list when `ready` holds for it.
fn job_when(core: &Core, what: &str, ready: impl Fn(&Job) -> bool) -> Job {
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        let job = core.jobs().unwrap().into_iter().next();
        if let Some(job) = job.filter(&ready) {
            return job;
        }
        assert!(Instant::now() < deadline, "{what}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// The process of the import no longer runs: a mark that is still in `library.json` names no
/// process, which counts as stopped (`import_stopped`).
fn end_the_process_of_the_import(folder: &Path) {
    let path = folder.join(crate::config::LIBRARY_FILE);
    let mut file: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    file.as_object_mut().unwrap().remove("importer");
    fs::write(&path, file.to_string()).unwrap();
}

/// The user stops an import into a new library while its second book is on its way, and the
/// process ends before that book does. The library stays, with the first book.
#[test]
fn the_books_that_arrived_stay_if_the_process_ends_inside_the_book_after_a_stop() {
    let dir = tempfile::tempdir().unwrap();
    let app = start(dir.path());
    let source = calibre(dir.path());
    app.hold_jobs(true);
    app.let_jobs_take(1);
    let into = ImportInto::NewLibrary("Calibre".into());
    let job = app.start_import(Some(source), &into, &[]).unwrap();
    let first = job_when(&app, "the first book did not arrive", |j| j.done == 1);
    let folder = app.library(&job.library).unwrap().data_folder;

    // The second book takes long: it waits for the lock of the library until the end.
    let store = app.store(&job.library).unwrap();
    let busy = lock_store(&store).unwrap();
    app.let_jobs_take(1);
    // The import can also wait for the lock just before the book: `current` stays then.
    let deadline = Instant::now() + Duration::from_secs(2);
    while app.jobs().unwrap()[0].current == first.current && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(import_marked(&folder).unwrap());
    app.stop_job(job.id).unwrap();

    end_the_process_of_the_import(&folder);
    let next = start(dir.path());
    next.hold_libraries();
    let libraries = next.libraries().unwrap();
    assert!(
        libraries.iter().any(|l| l.id == job.library),
        "the next start removed the library with the book that arrived: {libraries:?}"
    );
    let books = next.list_books(&job.library, &BookQuery::default());
    assert_eq!(books.unwrap().len(), 1);
    drop(busy);
}

/// A stop takes the mark only of an import that this core runs in the background. The import
/// of a call and an import that went to another process keep it, and another job has none.
#[test]
fn a_stop_takes_the_mark_only_of_an_import_in_the_background() {
    let jobs = Jobs::default();
    let library = |name: &str| LibraryId(name.into());
    let add = |kind, name: &str| jobs.add(kind, &library(name), 1).unwrap();
    let stop = |slot: &super::Slot| jobs.stop(slot.snapshot().id).unwrap();

    let import = add(JobKind::Import, "background");
    assert_eq!(stop(&import), Some(library("background")));

    let of_a_call = jobs
        .add_on_caller(JobKind::Import, &library("call"), 1)
        .unwrap();
    assert_eq!(stop(&of_a_call), None);

    let handed = add(JobKind::Import, "handed");
    handed.handed.store(true, Ordering::SeqCst);
    assert_eq!(stop(&handed), None);

    let ended = add(JobKind::Import, "ended");
    ended.finish(JobState::Failed, None);
    assert_eq!(stop(&ended), None);

    assert_eq!(stop(&add(JobKind::Compact, "compaction")), None);
}
