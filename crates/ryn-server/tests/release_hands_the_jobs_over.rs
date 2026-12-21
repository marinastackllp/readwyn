//! `Server::release` gives up the libraries: when the user turns Readwyn server off, the
//! background server releases them, and the app takes them back (`docs/engine/server.md`,
//! "Which process holds the libraries"). Before the lock goes, each running job stops and
//! ends, so no job of this process writes next to the process that takes the libraries.
//! A job that the user did not stop goes on in that process, with its ID.

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use ryn_api::calls::*;
use ryn_api::{BookId, BookQuery, ImportInto, Job, JobId, JobState};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_server::{LibraryLock, Server, ServerConfig};
use ryn_store::StepClock;

fn clock() -> Arc<StepClock> {
    StepClock::at(1_800_000_000_000, 1000)
}

fn core(paths: &Paths) -> Arc<Core> {
    Arc::new(
        Core::new(
            paths.clone(),
            Services {
                clock: clock(),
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

/// The server of a process that holds the libraries of `paths`.
fn server(paths: &Paths) -> Arc<Server> {
    let lock = LibraryLock::try_take(&paths.app_support)
        .unwrap()
        .expect("no other process holds the libraries");
    Server::with_lock(core(paths), clock(), lock, "Mac A".into()).unwrap()
}

fn wait_for(core: &Core, id: JobId, what: &str, ready: impl Fn(&Job) -> bool) -> Job {
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        let job = core
            .jobs()
            .unwrap()
            .into_iter()
            .find(|j| j.id == id)
            .unwrap_or_else(|| panic!("the job {id:?} is not in the list"));
        if ready(&job) {
            return job;
        }
        assert!(Instant::now() < deadline, "{what}: {job:?}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn book_ids(core: &Core, library: &ryn_api::LibraryId) -> Vec<BookId> {
    let mut ids: Vec<BookId> = core
        .list_books(library, &BookQuery::default())
        .unwrap()
        .into_iter()
        .map(|row| row.id)
        .collect();
    ids.sort();
    ids
}

fn calibre(home: &Path) -> (std::path::PathBuf, Vec<BookId>) {
    let root = home.join("Calibre Library");
    let books = ryn_fixtures::calibre::write_standard_library(&root);
    let ids = books.iter().map(|b| BookId(b.id as u64)).collect();
    (root, ids)
}

#[test]
fn an_import_of_the_released_server_goes_on_in_the_process_that_takes_the_libraries() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    ServerConfig {
        port: 0,
        ..ServerConfig::default()
    }
    .save(&paths.app_support)
    .unwrap();
    let (source, expected) = calibre(dir.path());

    // The background server imports one book, then the user turns Readwyn server off.
    let background = server(&paths);
    let library = background.core().libraries().unwrap()[0].id.clone();
    background.core().hold_jobs(true);
    background.core().let_jobs_take(1);
    let job = background
        .core()
        .start_import(Some(source), &ImportInto::Library(library.clone()), &[])
        .unwrap();
    wait_for(
        background.core(),
        job.id,
        "the first book did not arrive",
        |j| j.done == 1,
    );
    background.release();

    // The job of the background server ended before the lock went: it writes nothing more.
    // The released core opens no library: the log on disk tells.
    assert_eq!(book_ids(&core(&paths), &library).len(), 1);

    // The app takes the libraries back, and the import goes on there.
    let app = server(&paths);
    let ended = wait_for(app.core(), job.id, "the import did not finish", |j| {
        j.state != JobState::Running
    });
    assert_eq!(ended.state, JobState::Done, "{ended:?}");
    assert_eq!(ended.done, expected.len() as u32);
    assert_eq!(
        book_ids(app.core(), &library),
        expected,
        "each book of the calibre library is in once"
    );
}

#[test]
fn a_job_that_the_user_stopped_stays_stopped_after_the_release() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(&dir.path().join("home"));
    ServerConfig {
        port: 0,
        ..ServerConfig::default()
    }
    .save(&paths.app_support)
    .unwrap();
    let (source, _) = calibre(dir.path());
    let background = server(&paths);
    let library = background.core().libraries().unwrap()[0].id.clone();
    background.core().hold_jobs(true);
    let job = background
        .core()
        .start_import(Some(source), &ImportInto::Library(library.clone()), &[])
        .unwrap();
    background.core().stop_job(job.id).unwrap();
    background.release();

    let app = server(&paths);
    assert!(app.core().jobs().unwrap().iter().all(|j| j.id != job.id));
    assert!(book_ids(app.core(), &library).is_empty());
}
