//! A job that runs in the app when the user turns on "Readwyn server" goes on in the
//! background server (`docs/engine/server.md`, "Which process holds the libraries"). The app
//! stops the job and hands it over (`Core::close_all`). The core of the background server
//! starts it again where it stopped when it takes the libraries
//! (`Core::continue_handed_jobs`, which `Server::with_lock` calls). The list shows one job
//! that goes on, and the job ends with the result of a job that ran without the switch.

#[path = "../support/mod.rs"]
mod support;

use std::time::{Duration, Instant};

use ryn_api::calls::*;
use ryn_api::health::{Check, DetailField};
use ryn_api::{BookId, BookQuery, ImportInto, Job, JobId, JobKind, JobState, LibraryId};
use ryn_core::Core;
use ryn_fixtures::books::{self, BookSpec};
use ryn_http::{Method, Response};
use support::{Env, OpenLibraryBook};

fn job_of(core: &Core, id: JobId) -> Job {
    core.jobs()
        .unwrap()
        .into_iter()
        .find(|j| j.id == id)
        .unwrap_or_else(|| panic!("the job {id:?} is not in the list"))
}

fn wait_for(core: &Core, id: JobId, what: &str, ready: impl Fn(&Job) -> bool) -> Job {
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        let job = job_of(core, id);
        if ready(&job) {
            return job;
        }
        assert!(Instant::now() < deadline, "{what}: {job:?}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn finished(core: &Core, id: JobId) -> Job {
    wait_for(core, id, "the job did not finish", |j| {
        j.state != JobState::Running
    })
}

/// The user turns on "Readwyn server": the app gives up the libraries
/// (`Client::hand_over_to_agent` calls `Core::close_all`), and the background server takes
/// them with a core of its own on the same folders.
fn switch(env: &Env) -> Core {
    env.core.close_all();
    let server = holder(env);
    server.set_cover_pace(Duration::ZERO);
    server.continue_handed_jobs();
    server
}

/// The core of the next process that takes the libraries (`Server::with_lock`): it undoes
/// each import that did not end (`Core::hold_libraries`).
fn holder(env: &Env) -> Core {
    let core = Env::core_with(&env.paths, &env.http, &env.secrets);
    core.hold_libraries();
    core
}

/// The job of `id` in the app shows as running after the hand-over: the job goes on.
fn still_running_in_the_app(env: &Env, id: JobId) {
    assert_eq!(
        job_of(&env.core, id).state,
        JobState::Running,
        "the app shows the job as stopped while it goes on in the server"
    );
}

/// `text` without the folder of the test and the ID of the library: two runs have two
/// of each.
fn without_home(env: &Env, lib: &LibraryId, text: String) -> String {
    text.replace(&env.dir.path().display().to_string(), "<test>")
        .replace(&lib.to_string(), "<library>")
}

fn books_of(core: &Core, lib: &LibraryId) -> Vec<(BookId, String)> {
    let mut books: Vec<(BookId, String)> = core
        .list_books(lib, &BookQuery::default())
        .unwrap()
        .into_iter()
        .map(|row| (row.id, row.title))
        .collect();
    books.sort();
    books
}

#[test]
fn an_import_through_the_switch_goes_on_in_the_server_and_brings_each_book_once() {
    // The same import without the switch.
    let alone = Env::new();
    alone.calibre_library();
    let lib = alone.core.ensure_a_library().unwrap().unwrap();
    let job = alone
        .core
        .start_import(None, &ImportInto::Library(lib.id.clone()), &[])
        .unwrap();
    let expected = finished(&alone.core, job.id);
    assert_eq!(expected.state, JobState::Done, "{expected:?}");
    let expected_books = books_of(&alone.core, &lib.id);
    assert!(expected_books.len() > 2);

    // The import brings one book, then the user turns on Readwyn server.
    let env = Env::new();
    env.calibre_library();
    let mine = env.core.ensure_a_library().unwrap().unwrap();
    env.core.hold_jobs(true);
    env.core.let_jobs_take(1);
    let job = env
        .core
        .start_import(None, &ImportInto::Library(mine.id.clone()), &[])
        .unwrap();
    wait_for(&env.core, job.id, "the first book did not arrive", |j| {
        j.done == 1
    });
    let server = switch(&env);
    still_running_in_the_app(&env, job.id);

    let moved = job_of(&server, job.id);
    assert_eq!(moved.kind, JobKind::Import);
    assert_eq!(moved.library, mine.id);
    let ended = finished(&server, job.id);
    assert_eq!(ended.state, JobState::Done, "{ended:?}");
    assert_eq!(
        (ended.done, ended.total, ended.percent),
        (expected.done, expected.total, 100)
    );
    assert_eq!(ended.warnings, expected.warnings);
    assert_eq!(ended.problem_books, expected.problem_books);
    assert_eq!(
        books_of(&server, &mine.id),
        expected_books,
        "each book of the calibre library is in once"
    );
}

#[test]
fn a_job_that_the_user_stopped_does_not_go_on_in_the_server() {
    let env = Env::new();
    env.calibre_library();
    let mine = env.core.ensure_a_library().unwrap().unwrap();
    env.core.hold_jobs(true);
    let job = env
        .core
        .start_import(None, &ImportInto::Library(mine.id.clone()), &[])
        .unwrap();
    env.core.stop_job(job.id).unwrap();

    let server = switch(&env);

    assert_eq!(job_of(&env.core, job.id).state, JobState::Stopped);
    assert!(server.jobs().unwrap().iter().all(|j| j.id != job.id));
    assert!(books_of(&server, &mine.id).is_empty());
}

#[test]
fn a_compaction_through_the_switch_ends_in_the_server() {
    let env = Env::new();
    let lib = env.imported();
    env.core.remove_book(&lib, BookId(3)).unwrap();
    let kept = books_of(&env.core, &lib);
    env.core.hold_jobs(true);
    let job = env.core.start_compact(&lib).unwrap();

    let server = switch(&env);
    still_running_in_the_app(&env, job.id);

    let ended = finished(&server, job.id);
    assert_eq!(ended.state, JobState::Done, "{ended:?}");
    assert_eq!(ended.kind, JobKind::Compact);
    let stats = server.library_stats(&lib).unwrap();
    assert_eq!(stats.removed_books, 0);
    assert!(stats.compacted_at.is_some());
    assert_eq!(books_of(&server, &lib), kept);
}

const GOOGLE_SEARCH: &str = "https://www.googleapis.com/books/v1/volumes?q=";
const GOOGLE_COVER: &str = "https://books.google.com/books/content?id=g1";

fn jpeg(width: u16, height: u16) -> Vec<u8> {
    books::cover_jpeg_sized([200, 120, 40], [20, 20, 80], width, height)
}

/// An imported library where every book has a 400 x 600 cover on Google Books.
fn library_with_covers(env: &Env) -> (LibraryId, Vec<BookId>) {
    let lib = env.imported();
    env.core.set_cover_pace(Duration::ZERO);
    env.http.on(
        Method::Get,
        GOOGLE_SEARCH,
        Response::ok(format!(
            r#"{{"totalItems":1,"items":[{{"id":"g1","volumeInfo":{{"title":"Any","imageLinks":{{"thumbnail":"{GOOGLE_COVER}"}}}}}}]}}"#
        )),
    );
    env.http
        .on(Method::Get, GOOGLE_COVER, Response::ok(jpeg(400, 600)));
    let books = books_of(&env.core, &lib).into_iter().map(|b| b.0).collect();
    (lib, books)
}

fn sorted_requests(env: &Env) -> Vec<String> {
    let mut urls: Vec<String> = env.http.requests().into_iter().map(|r| r.url).collect();
    urls.sort();
    urls
}

#[test]
fn find_better_covers_through_the_switch_goes_on_with_the_books_left() {
    // The same run without the switch.
    let alone = Env::new();
    let (alone_lib, books) = library_with_covers(&alone);
    assert!(books.len() > 2);
    let job = alone.core.start_find_covers(&alone_lib, &books).unwrap();
    assert_eq!(finished(&alone.core, job.id).state, JobState::Done);
    let mut expected = alone.core.found_covers(job.id).unwrap();
    expected.job = None;
    let expected_requests = sorted_requests(&alone);

    // The run looks at one book, then the user turns on Readwyn server.
    let env = Env::new();
    let (lib, books) = library_with_covers(&env);
    env.core.hold_jobs(true);
    env.core.let_jobs_take(1);
    let job = env.core.start_find_covers(&lib, &books).unwrap();
    wait_for(&env.core, job.id, "the first book was not looked at", |j| {
        j.done == 1
    });
    let server = switch(&env);
    still_running_in_the_app(&env, job.id);

    let ended = finished(&server, job.id);
    assert_eq!(ended.state, JobState::Done, "{ended:?}");
    assert_eq!(
        (ended.done, ended.total),
        (books.len() as u32, books.len() as u32)
    );
    let mut found = server.found_covers(job.id).unwrap();
    assert_eq!(found.job, Some(job.id));
    found.job = None;
    assert_eq!(
        without_home(&env, &lib, format!("{found:?}")),
        without_home(&alone, &alone_lib, format!("{expected:?}")),
        "the run through the switch finds what a run without it finds"
    );
    assert_eq!(
        sorted_requests(&env),
        expected_requests,
        "each book is looked up once"
    );

    // The review of the run applies in the server.
    let first = found.changes[0].book;
    assert_eq!(server.apply_found_covers(job.id, &[first]).unwrap(), 1);
}

const EMMA_ISBN: &str = "9780141439587";

fn added(env: &Env, lib: &LibraryId, spec: &BookSpec) -> BookId {
    let name = format!("{}.epub", spec.title);
    let path = env.file(&name, &books::epub(spec));
    let report = env.core.add_books(lib, &[path]).unwrap();
    report.added[0]
}

/// Three books without a cover and a description. Open Library knows only Emma.
fn library_with_missing_details(env: &Env) -> LibraryId {
    let lib = env.core.create_library("Home").unwrap().id;
    env.core.set_cover_pace(Duration::ZERO);
    let mut emma = BookSpec::new("Emma", "Jane Austen");
    emma.isbn = Some(EMMA_ISBN.into());
    added(env, &lib, &emma);
    let mut other = BookSpec::new("Not on any source", "Nobody");
    other.isbn = Some("9780000000002".into());
    added(env, &lib, &other);
    let mut third = BookSpec::new("Nor this one", "Somebody");
    third.isbn = Some("9780000000019".into());
    added(env, &lib, &third);
    env.on_open_library(&OpenLibraryBook {
        isbn: EMMA_ISBN,
        pages: Some(474),
        cover: Some(7),
        description: "Matchmaking in Highbury.",
        subjects: &["Fiction"],
    });
    env.http.on(
        Method::Get,
        "https://covers.openlibrary.org/b/id/7.jpg",
        Response::ok(jpeg(400, 600)),
    );
    env.core
        .set_health_fields(&[DetailField::Cover, DetailField::Description])
        .unwrap();
    lib
}

#[test]
fn fetch_missing_details_through_the_switch_goes_on_with_the_books_left() {
    // The same run without the switch.
    let alone = Env::new();
    let alone_lib = library_with_missing_details(&alone);
    let job = alone
        .core
        .start_health_fetch(&alone_lib, Check::MissingDetails)
        .unwrap();
    assert_eq!(job.total, 3);
    assert_eq!(finished(&alone.core, job.id).state, JobState::Done);
    let mut expected = alone.core.found_details(job.id).unwrap();
    expected.job = None;
    assert_eq!(expected.changes.len(), 1, "{expected:?}");
    let expected_requests = sorted_requests(&alone);

    // The run looks at one book, then the user turns on Readwyn server.
    let env = Env::new();
    let lib = library_with_missing_details(&env);
    env.core.hold_jobs(true);
    env.core.let_jobs_take(1);
    let job = env
        .core
        .start_health_fetch(&lib, Check::MissingDetails)
        .unwrap();
    wait_for(&env.core, job.id, "the first book was not looked at", |j| {
        j.done == 1
    });
    let server = switch(&env);
    still_running_in_the_app(&env, job.id);

    let ended = finished(&server, job.id);
    assert_eq!(ended.state, JobState::Done, "{ended:?}");
    assert_eq!((ended.done, ended.total), (3, 3));
    let mut found = server.found_details(job.id).unwrap();
    assert_eq!(found.job, Some(job.id));
    found.job = None;
    assert_eq!(
        without_home(&env, &lib, format!("{found:?}")),
        without_home(&alone, &alone_lib, format!("{expected:?}")),
        "the run through the switch finds what a run without it finds"
    );
    assert_eq!(
        sorted_requests(&env),
        expected_requests,
        "each book is looked up once"
    );
}

/// The call `import_calibre` (`ryn-check`, or another Mac) runs its import on the thread
/// of the call. It does not move: the call fails and leaves no library, and
/// `Core::close_all` returns only after that, so nothing of the call writes after the
/// process gave up the libraries.
#[test]
fn close_all_waits_for_the_import_of_an_import_calibre_call() {
    let env = Env::new();
    env.calibre_library();
    env.core.hold_jobs(true);
    env.core.let_jobs_take(1);
    std::thread::scope(|scope| {
        let call = scope.spawn(|| env.core.import_calibre(None));
        let deadline = Instant::now() + Duration::from_secs(60);
        while !env.core.jobs().unwrap().iter().any(|j| j.done == 1) {
            assert!(Instant::now() < deadline, "the first book did not arrive");
            std::thread::sleep(Duration::from_millis(10));
        }

        env.core.close_all();

        // The call removed its library before close_all returned.
        assert!(
            env.core.libraries().unwrap().is_empty(),
            "close_all returned while the import of the call still ran"
        );
        assert!(call.join().unwrap().is_err());
    });
}

/// The data folder of the library `id`.
fn data_folder(core: &Core, id: &LibraryId) -> std::path::PathBuf {
    core.libraries()
        .unwrap()
        .into_iter()
        .find(|l| l.id == *id)
        .map(|l| l.data_folder)
        .expect("the library is in the list")
}

/// The mark of an import in the identity file of the library in `folder`, if any: the ID of
/// the process of the import.
fn import_mark(folder: &std::path::Path) -> Option<u64> {
    let bytes = std::fs::read(folder.join("library.json")).unwrap();
    let file: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    file["importing"]
        .as_bool()
        .unwrap_or(false)
        .then(|| file["importer"].as_u64().unwrap_or(0))
}

/// The ID of a process that no longer runs: a child process that ended.
fn ended_process() -> u32 {
    let mut child = std::process::Command::new("true").spawn().unwrap();
    let pid = child.id();
    child.wait().unwrap();
    pid
}

/// An import into a new library that the app handed over and starts again in the server.
/// The import brought one book.
fn handed_new_import(env: &Env) -> (JobId, LibraryId) {
    env.calibre_library();
    env.core.hold_jobs(true);
    env.core.let_jobs_take(1);
    let job = env
        .core
        .start_import(None, &ImportInto::NewLibrary("Imported".into()), &[])
        .unwrap();
    wait_for(&env.core, job.id, "the first book did not arrive", |j| {
        j.done == 1
    });
    env.core.close_all();
    (job.id, job.library)
}

/// The process that handed an import over ends before the process that takes the
/// libraries starts: the mark of the import names a process that no longer runs. The new
/// core does not undo the import that waits in `jobs-to-continue.json`: it goes on there.
#[test]
fn an_import_that_waits_for_the_next_process_is_not_undone_at_its_start() {
    let env = Env::new();
    let (job, lib) = handed_new_import(&env);
    let folder = data_folder(&env.core, &lib);
    assert!(import_mark(&folder).is_some());
    let identity = format!(
        "{{\"id\":{},\"format\":1,\"importing\":true,\"importer\":{}}}",
        serde_json::to_string(&lib).unwrap(),
        ended_process()
    );
    std::fs::write(folder.join("library.json"), identity).unwrap();

    let server = holder(&env);
    server.set_cover_pace(Duration::ZERO);
    assert!(
        server.libraries().unwrap().iter().any(|l| l.id == lib),
        "the start undid an import that waits to go on"
    );
    server.continue_handed_jobs();
    let ended = finished(&server, job);
    assert_eq!(ended.state, JobState::Done, "{ended:?}");
    assert_eq!(import_mark(&folder), None);
}

/// A handed-over import that cannot start again in the next process (its calibre folder
/// is gone) fails there, and its mark goes: the books that arrived stay, and the next
/// start does not undo the import.
#[test]
fn a_handed_import_that_cannot_start_again_keeps_its_books() {
    let env = Env::new();
    let (job, lib) = handed_new_import(&env);
    let folder = data_folder(&env.core, &lib);
    let calibre = env.home().join("Calibre Library");
    std::fs::rename(&calibre, calibre.with_extension("moved")).unwrap();

    let server = holder(&env);
    server.continue_handed_jobs();
    let ended = job_of(&server, job);
    assert_eq!(ended.state, JobState::Failed, "{ended:?}");
    assert_eq!(
        import_mark(&folder),
        None,
        "the failed import keeps its mark"
    );
    drop(server);
    let again = holder(&env);
    assert_eq!(books_of(&again, &lib).len(), 1);
}

/// A list of jobs that waits already and that does not read (a disk error) is never taken
/// as no list: the hand-over keeps the list as it is, and the jobs of this process fail
/// with the message of the fault instead of a move that would lose them. The memory file
/// of this process opens, and its read fails with a disk error.
#[cfg(target_os = "linux")]
#[test]
fn a_hand_over_stops_when_the_waiting_list_does_not_read() {
    let env = Env::new();
    let list = env.paths.jobs_to_continue_file();
    let memory = std::path::PathBuf::from(format!("/proc/{}/mem", std::process::id()));
    env.calibre_library();
    let mine = env.core.ensure_a_library().unwrap().unwrap();
    env.core.hold_jobs(true);
    env.core.let_jobs_take(1);
    let job = env
        .core
        .start_import(None, &ImportInto::Library(mine.id.clone()), &[])
        .unwrap();
    wait_for(&env.core, job.id, "the first book did not arrive", |j| {
        j.done == 1
    });
    std::os::unix::fs::symlink(&memory, &list).unwrap();
    env.core.close_all();
    let stopped = job_of(&env.core, job.id);
    assert_eq!(stopped.state, JobState::Failed, "{stopped:?}");
    assert_eq!(
        stopped.message.as_deref(),
        Some(ryn_api::fault::Fault::DiskError.message().as_str())
    );
    assert!(list.symlink_metadata().unwrap().file_type().is_symlink());
    // The imports of the list are not known: the server keeps every upload folder.
    assert!(env.core.handed_imports().is_err());
}

/// The list of the handed jobs does not read when the next process takes the libraries (a
/// disk error): no job starts, the list stays, the new library of the import stays with
/// its mark, and the list of the jobs shows the fault: a failed import job of that library
/// with the message of the fault. The memory file of this process opens, and its read
/// fails with a disk error.
#[cfg(target_os = "linux")]
#[test]
fn a_list_of_handed_jobs_that_does_not_read_shows_its_fault() {
    let env = Env::new();
    let (job, lib) = handed_new_import(&env);
    let folder = data_folder(&env.core, &lib);
    let identity = format!(
        "{{\"id\":{},\"format\":1,\"importing\":true,\"importer\":{}}}",
        serde_json::to_string(&lib).unwrap(),
        ended_process()
    );
    std::fs::write(folder.join("library.json"), identity).unwrap();
    let list = env.paths.jobs_to_continue_file();
    std::fs::rename(&list, list.with_extension("kept")).unwrap();
    let memory = std::path::PathBuf::from(format!("/proc/{}/mem", std::process::id()));
    std::os::unix::fs::symlink(&memory, &list).unwrap();

    let server = holder(&env);
    server.continue_handed_jobs();
    assert!(server.libraries().unwrap().iter().any(|l| l.id == lib));
    let jobs = server.jobs().unwrap();
    assert!(
        jobs.iter()
            .all(|j| j.id != job || j.state != JobState::Running),
        "{jobs:?}"
    );
    assert!(
        jobs.iter().any(|j| j.library == lib
            && j.kind == JobKind::Import
            && j.state == JobState::Failed
            && j.message.as_deref() == Some(ryn_api::fault::Fault::DiskError.message().as_str())),
        "the fault of the list shows in no job: {jobs:?}"
    );
    assert!(list.symlink_metadata().unwrap().file_type().is_symlink());
    assert!(import_mark(&folder).is_some());
}

/// The list of the handed jobs reads, but it neither goes nor becomes an empty list (its
/// folder is read-only): no job starts, the list stays as it was, and the imports keep their
/// marks, so the next process continues the jobs. The list of the jobs shows each job of the
/// list as failed with the message of the fault, and a later start does not undo the
/// import. Root writes into a read-only folder, so the test checks nothing as root.
#[cfg(unix)]
#[test]
fn a_list_of_handed_jobs_that_neither_goes_nor_empties_shows_its_jobs_as_failed() {
    use std::os::unix::fs::PermissionsExt as _;
    let env = Env::new();
    let (_, lib) = handed_new_import(&env);
    let folder = data_folder(&env.core, &lib);
    let importer = ended_process();
    let identity = format!(
        "{{\"id\":{},\"format\":1,\"importing\":true,\"importer\":{importer}}}",
        serde_json::to_string(&lib).unwrap(),
    );
    std::fs::write(folder.join("library.json"), identity).unwrap();
    let list = env.paths.jobs_to_continue_file();
    let before = std::fs::read(&list).unwrap();

    let server = holder(&env);
    let app_folder = env.paths.app_support.clone();
    let mode = std::fs::metadata(&app_folder).unwrap().permissions();
    std::fs::set_permissions(&app_folder, std::fs::Permissions::from_mode(0o555)).unwrap();
    // SAFETY: a call without arguments.
    let root = unsafe { libc::geteuid() } == 0;
    server.continue_handed_jobs();
    std::fs::set_permissions(&app_folder, mode).unwrap();
    if root {
        ryn_test_rules::skip("the test runs as the superuser, who writes every folder");
        return;
    }

    let jobs = server.jobs().unwrap();
    assert!(
        jobs.iter().all(|j| j.state != JobState::Running),
        "a job started: {jobs:?}"
    );
    assert!(
        jobs.iter().any(|j| j.library == lib
            && j.kind == JobKind::Import
            && j.state == JobState::Failed
            && j.message.as_deref() == Some(ryn_api::fault::Fault::NoAccess.message().as_str())),
        "the job of the list shows no fault: {jobs:?}"
    );
    assert_eq!(std::fs::read(&list).unwrap(), before, "the list changed");
    assert_eq!(import_mark(&folder), Some(u64::from(importer)));

    drop(server);
    let again = holder(&env);
    assert!(
        again.libraries().unwrap().iter().any(|l| l.id == lib),
        "the start undid an import that waits to go on"
    );
    assert_eq!(import_mark(&folder), Some(u64::from(importer)));
}

/// A list of handed jobs that does not parse (a job of a newer version, or a damaged file)
/// stays as it is: no job starts, the list is not removed, and each job of the list whose
/// kind and library read shows as failed with the message of the file. The imports of the
/// list are not known: the server keeps every upload folder, and a later start does not
/// undo the import.
#[test]
fn a_list_of_handed_jobs_that_does_not_parse_stays() {
    a_list_of_a_newer_version_stays(|handed| {
        handed[0]["work"] = serde_json::json!({ "transcribe": { "voice": "Ava" } });
    });
}

/// A state, a kind, or a step of a job that this version does not know is a list of a
/// newer version too: the answers of a newer server read such a job (`ryn_api::newer`), but
/// the list stays as it is for the newer process that continues it.
#[test]
fn a_list_with_a_job_state_of_a_newer_version_stays() {
    a_list_of_a_newer_version_stays(|handed| {
        handed[0]["job"]["state"] = "paused".into();
    });
    a_list_of_a_newer_version_stays(|handed| {
        handed[0]["job"]["step"] = serde_json::json!({ "proofreading": 2 });
    });
}

fn a_list_of_a_newer_version_stays(edit: impl Fn(&mut serde_json::Value)) {
    let env = Env::new();
    let (job, lib) = handed_new_import(&env);
    let folder = data_folder(&env.core, &lib);
    let identity = format!(
        "{{\"id\":{},\"format\":1,\"importing\":true,\"importer\":{}}}",
        serde_json::to_string(&lib).unwrap(),
        ended_process()
    );
    std::fs::write(folder.join("library.json"), identity).unwrap();
    let list = env.paths.jobs_to_continue_file();
    let mut handed: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&list).unwrap()).unwrap();
    edit(&mut handed);
    let newer = serde_json::to_vec_pretty(&handed).unwrap();
    std::fs::write(&list, &newer).unwrap();
    let message = ryn_text::text!("core-file-unreadable", what = "tasks");

    let server = holder(&env);
    server.continue_handed_jobs();

    let jobs = server.jobs().unwrap();
    assert!(
        jobs.iter()
            .all(|j| j.id != job || j.state != JobState::Running),
        "{jobs:?}"
    );
    let shown: Vec<&Job> = jobs
        .iter()
        .filter(|j| {
            j.library == lib
                && j.kind == JobKind::Import
                && j.state == JobState::Failed
                && j.message.as_deref() == Some(message.as_str())
        })
        .collect();
    assert_eq!(
        shown.len(),
        1,
        "the list shows in no job, or twice: {jobs:?}"
    );
    assert_eq!(std::fs::read(&list).unwrap(), newer, "the list changed");
    assert!(server.handed_imports().is_err());
    assert!(import_mark(&folder).is_some());
    drop(server);
    let again = holder(&env);
    assert!(
        again.libraries().unwrap().iter().any(|l| l.id == lib),
        "the start undid an import that waits in the list"
    );
    assert_eq!(std::fs::read(&list).unwrap(), newer, "the list changed");
}
