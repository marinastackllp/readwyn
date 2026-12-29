use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::support::{Env, OpenLibraryBook, START};
use ryn_api::calls::*;
use ryn_api::health::{BookMerge, Check, DetailField, FieldPick};
use ryn_api::{BookId, BookQuery, ImportInto, Job, JobId, JobKind, JobState, LibraryId};
use ryn_core::Core;
use ryn_fixtures::books::{self, BookSpec};
use ryn_http::{Method, Response};
use ryn_store::StepClock;

const DUNE_EMMA_AND_PIRANESI: [BookId; 3] = [BookId(1), BookId(3), BookId(7)];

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
        std::thread::sleep(Duration::from_millis(1));
    }
}

fn finished(core: &Core, id: JobId) -> Job {
    wait_for(core, id, "the job did not finish", |j| {
        j.state != JobState::Running
    })
}

fn switch(env: &Env) -> Core {
    env.core.close_all();
    let server = holder(env);
    server.set_cover_pace(Duration::ZERO);
    server.continue_handed_jobs();
    server
}

fn holder(env: &Env) -> Core {
    let core = Env::core_with(&env.paths, &env.http, &env.secrets);
    core.hold_libraries();
    core
}

fn still_running_in_the_app(env: &Env, id: JobId) {
    assert_eq!(
        job_of(&env.core, id).state,
        JobState::Running,
        "the app shows the job as stopped while it goes on in the server"
    );
}

fn without_home(env: &Env, lib: &LibraryId, text: String) -> String {
    // The text is a debug text, which has two backslashes for each one of a path of Windows.
    let home = format!("{:?}", env.dir.path());
    text.replace(home.trim_matches('"'), "<test>")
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

fn calibre_without_the_cover_of_dune(env: &Env) {
    let dune = env
        .calibre_books(&DUNE_EMMA_AND_PIRANESI)
        .join("Frank Herbert/Dune (1)");
    std::fs::remove_file(dune.join("cover.jpg")).unwrap();
}

#[test]
fn an_import_through_the_switch_goes_on_in_the_server_and_brings_each_book_once() {
    let alone = Env::new();
    calibre_without_the_cover_of_dune(&alone);
    let lib = alone.core.ensure_a_library().unwrap().unwrap();
    let job = alone
        .core
        .start_import(None, &ImportInto::Library(lib.id.clone()), &[])
        .unwrap();
    let expected = finished(&alone.core, job.id);
    assert_eq!(expected.state, JobState::Done, "{expected:?}");
    let expected_books = books_of(&alone.core, &lib.id);
    assert_eq!(expected_books.len(), 3);
    assert_eq!(expected.problem_books, 1, "{expected:?}");

    let env = Env::new();
    calibre_without_the_cover_of_dune(&env);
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
fn an_import_through_the_switch_does_not_bring_back_a_removed_or_merged_book() {
    let env = Env::new();
    env.calibre_books(&[BookId(1), BookId(3), BookId(4), BookId(7)]);
    let mine = env.core.ensure_a_library().unwrap().unwrap();
    env.core.hold_jobs(true);
    env.core.let_jobs_take(3);
    let job = env
        .core
        .start_import(None, &ImportInto::Library(mine.id.clone()), &[])
        .unwrap();
    wait_for(&env.core, job.id, "the first books did not arrive", |j| {
        j.done == 3
    });
    let arrived: Vec<BookId> = books_of(&env.core, &mine.id).iter().map(|b| b.0).collect();
    let &[removed, kept, merged] = arrived.as_slice() else {
        panic!("three books arrived: {arrived:?}");
    };
    env.core.remove_book(&mine.id, removed).unwrap();
    env.core
        .merge_duplicates(
            &mine.id,
            &BookMerge {
                keep: kept,
                others: vec![merged],
                files: Vec::new(),
            },
        )
        .unwrap();

    let server = switch(&env);
    let ended = finished(&server, job.id);

    assert_eq!(ended.state, JobState::Done, "{ended:?}");
    assert_eq!((ended.done, ended.percent), (ended.total, 100));
    let books: Vec<BookId> = books_of(&server, &mine.id).iter().map(|b| b.0).collect();
    assert!(books.contains(&kept));
    assert!(
        !books.contains(&removed) && !books.contains(&merged),
        "the import brought back {removed} or {merged}: {books:?}"
    );
    assert_eq!(books.len() as u32, ended.total - 2);
}

#[test]
fn a_job_that_the_user_stopped_does_not_go_on_in_the_server() {
    let env = Env::new();
    env.calibre_books(&DUNE_EMMA_AND_PIRANESI);
    let mine = env.core.ensure_a_library().unwrap().unwrap();
    env.core.hold_jobs(true);
    let job = env
        .core
        .start_import(None, &ImportInto::Library(mine.id.clone()), &[])
        .unwrap();
    env.core.stop_job(job.id).unwrap();

    let server = switch(&env);

    assert_eq!(job_of(&env.core, job.id).state, JobState::Stopped);
    assert_eq!(job_of(&server, job.id).state, JobState::Stopped);
    assert!(books_of(&server, &mine.id).is_empty());
}

#[test]
fn a_compaction_through_the_switch_ends_in_the_server() {
    let env = Env::new();
    let lib = env.imported_books(&DUNE_EMMA_AND_PIRANESI);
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

const GOOGLE_COVER: &str = "https://books.google.com/books/content?id=g1";

fn jpeg(width: u16, height: u16) -> Vec<u8> {
    books::cover_jpeg_sized([200, 120, 40], [20, 20, 80], width, height)
}

fn library_with_covers(env: &Env) -> (LibraryId, Vec<BookId>) {
    let lib = env.imported_books(&DUNE_EMMA_AND_PIRANESI);
    env.core.set_cover_pace(Duration::ZERO);
    env.every_book_on_google(&lib, GOOGLE_COVER);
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
    let alone = Env::new();
    let (alone_lib, books) = library_with_covers(&alone);
    assert!(books.len() > 2);
    let job = alone.core.start_find_covers(&alone_lib, &books).unwrap();
    assert_eq!(finished(&alone.core, job.id).state, JobState::Done);
    let mut expected = alone.core.found_covers(job.id).unwrap();
    expected.job = None;
    let expected_requests = sorted_requests(&alone);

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

fn move_to_the_server(env: &Env) -> Core {
    env.core.release_libraries();
    env.core.close_all();
    let server = holder(env);
    server.continue_handed_jobs();
    server
}

fn move_back(env: &Env, server: Core) {
    env.core.close_all();
    server.release_libraries();
    env.core.hold_libraries();
    env.core.continue_handed_jobs();
}

#[test]
fn the_found_covers_of_an_ended_run_wait_for_the_review_through_the_switch() {
    let env = Env::new();
    let (lib, books) = library_with_covers(&env);
    let job = env.core.start_find_covers(&lib, &books).unwrap();
    let ended = finished(&env.core, job.id);
    assert_eq!(ended.state, JobState::Done, "{ended:?}");
    let found = env.core.found_covers(job.id).unwrap();
    let requests = env.http.requests().len();

    let server = move_to_the_server(&env);
    assert_eq!(job_of(&server, job.id), ended);
    assert_eq!(server.found_covers(job.id).unwrap(), found);
    let first = found.changes[0].book;
    assert_eq!(server.apply_found_covers(job.id, &[first]).unwrap(), 1);

    move_back(&env, server);
    assert_eq!(job_of(&env.core, job.id), ended);
    let second = found.changes[1].book;
    assert_eq!(env.core.apply_found_covers(job.id, &[second]).unwrap(), 1);
    assert_eq!(
        env.http.requests().len(),
        requests,
        "an ended run looked for covers again"
    );
}

#[test]
fn the_found_covers_of_a_stopped_run_wait_for_the_review_through_the_switch() {
    let env = Env::new();
    let (lib, books) = library_with_covers(&env);
    env.core.hold_jobs(true);
    env.core.let_jobs_take(1);
    let job = env.core.start_find_covers(&lib, &books).unwrap();
    wait_for(&env.core, job.id, "the first book was not looked at", |j| {
        j.done == 1
    });
    env.core.stop_job(job.id).unwrap();
    let ended = finished(&env.core, job.id);
    assert_eq!(ended.state, JobState::Stopped, "{ended:?}");

    let server = move_to_the_server(&env);
    assert_eq!(job_of(&server, job.id), ended);
    let found = server.found_covers(job.id).unwrap();
    assert_eq!(found.changes.len(), 1);
    let book = found.changes[0].book;
    assert_eq!(server.apply_found_covers(job.id, &[book]).unwrap(), 1);
}

#[test]
fn the_found_details_of_an_ended_run_wait_for_the_review_through_the_switch() {
    let env = Env::new();
    let lib = library_with_missing_details(&env);
    let job = env
        .core
        .start_health_fetch(&lib, Check::MissingDetails)
        .unwrap();
    let ended = finished(&env.core, job.id);
    let found = env.core.found_details(job.id).unwrap();

    let server = move_to_the_server(&env);
    assert_eq!(job_of(&server, job.id), ended);
    assert_eq!(server.found_details(job.id).unwrap(), found);
    let pick = FieldPick {
        book: found.changes[0].book,
        field: DetailField::Description,
    };
    assert_eq!(server.apply_found_details(job.id, &[pick]).unwrap(), 1);
}

fn ids(core: &Core) -> Vec<JobId> {
    core.jobs().unwrap().iter().map(|j| j.id).collect()
}

#[test]
fn each_run_of_a_library_that_is_there_moves_through_the_switch() {
    let env = Env::new();
    let (lib, books) = library_with_covers(&env);
    let import = env.core.jobs().unwrap()[0].id;
    let run = |books: &[BookId]| {
        let job = env.core.start_find_covers(&lib, books).unwrap().id;
        assert_eq!(finished(&env.core, job).state, JobState::Done);
        job
    };
    let first = run(&books[..1]);
    let last = run(&books[1..2]);
    let server = move_to_the_server(&env);
    assert_eq!(ids(&server), [import, first, last]);
    assert_eq!(server.found_covers(first).unwrap().changes.len(), 1);

    server.create_library("Other").unwrap();
    server.delete_library(&lib).unwrap();
    server.release_libraries();
    let next = holder(&env);
    next.continue_handed_jobs();
    assert_eq!(ids(&next), [import]);
}

fn with_clock(env: &Env, clock: Arc<dyn ryn_store::Clock>) -> Core {
    let core = Env::core_with_clock(
        &env.paths,
        &env.http,
        &env.secrets,
        &env.dictionaries,
        clock,
    );
    core.hold_libraries();
    core.set_cover_pace(Duration::ZERO);
    core.continue_handed_jobs();
    core
}

#[test]
fn an_ended_job_and_its_results_stay_for_twelve_hours_also_after_a_kill() {
    const HOUR: i64 = 60 * 60 * 1000;
    let env = Env::new();
    let (lib, books) = library_with_covers(&env);
    env.core.release_libraries();
    let after = |hours: i64| with_clock(&env, StepClock::at(START + hours * HOUR, 1));

    let killed = after(0);
    let job = killed.start_find_covers(&lib, &books).unwrap();
    let ended = finished(&killed, job.id);
    let found = killed.found_covers(job.id).unwrap();
    assert!(!found.changes.is_empty());
    let compact = killed.start_compact(&lib).unwrap();
    let compacted = finished(&killed, compact.id);
    let files = |folder: &std::path::Path| std::fs::read_dir(folder).unwrap().count();
    let covers = ryn_core::better_covers::found_folder(&env.paths.cache_root);
    assert_ne!(files(&covers), 0);
    let old = std::time::SystemTime::now() - Duration::from_secs(13 * 60 * 60);
    for cover in std::fs::read_dir(&covers).unwrap() {
        let cover = std::fs::File::options()
            .write(true)
            .open(cover.unwrap().path());
        cover.unwrap().set_modified(old).unwrap();
    }

    drop(killed);
    let next = after(11);
    assert_eq!(next.jobs().unwrap()[1..], [ended, compacted]);
    assert_eq!(next.found_covers(job.id).unwrap(), found);
    let first = found.changes[0].book;
    assert_eq!(next.apply_found_covers(job.id, &[first]).unwrap(), 1);

    drop(next);
    let late = after(13);
    assert_eq!(ids(&late), []);
    assert_eq!(files(&covers), 0);
}

#[test]
fn close_all_waits_for_the_import_of_an_import_calibre_call() {
    let env = Env::new();
    env.calibre_books(&DUNE_EMMA_AND_PIRANESI);
    env.core.hold_jobs(true);
    env.core.let_jobs_take(1);
    std::thread::scope(|scope| {
        let call = scope.spawn(|| env.core.import_calibre(None));
        let deadline = Instant::now() + Duration::from_secs(60);
        while !env.core.jobs().unwrap().iter().any(|j| j.done == 1) {
            assert!(Instant::now() < deadline, "the first book did not arrive");
            std::thread::sleep(Duration::from_millis(1));
        }

        env.core.close_all();

        assert!(
            env.core.libraries().unwrap().is_empty(),
            "close_all returned while the import of the call still ran"
        );
        assert!(call.join().unwrap().is_err());
    });
}

fn data_folder(core: &Core, id: &LibraryId) -> std::path::PathBuf {
    core.libraries()
        .unwrap()
        .into_iter()
        .find(|l| l.id == *id)
        .map(|l| l.data_folder)
        .expect("the library is in the list")
}

fn import_mark(folder: &std::path::Path) -> Option<u64> {
    let bytes = std::fs::read(folder.join("library.json")).unwrap();
    let file: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    file["importing"]
        .as_bool()
        .unwrap_or(false)
        .then(|| file["importer"].as_u64().unwrap_or(0))
}

fn ended_process() -> u32 {
    let mut child = if cfg!(windows) {
        std::process::Command::new("cmd")
            .args(["/C", "exit"])
            .spawn()
            .unwrap()
    } else {
        std::process::Command::new("true").spawn().unwrap()
    };
    let pid = child.id();
    child.wait().unwrap();
    pid
}

fn handed_new_import(env: &Env) -> (JobId, LibraryId) {
    env.calibre_books(&DUNE_EMMA_AND_PIRANESI);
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

/// `/proc/<pid>/mem` opens, and its read fails with a disk error.
#[cfg(target_os = "linux")]
#[test]
fn a_hand_over_stops_when_the_waiting_list_does_not_read() {
    let env = Env::new();
    let list = env.paths.jobs_to_continue_file();
    let memory = std::path::PathBuf::from(format!("/proc/{}/mem", std::process::id()));
    env.calibre_books(&DUNE_EMMA_AND_PIRANESI);
    env.core.hold_jobs(true);
    env.core.let_jobs_take(1);
    let job = env
        .core
        .start_import(None, &ImportInto::NewLibrary("Imported".into()), &[])
        .unwrap();
    wait_for(&env.core, job.id, "the first book did not arrive", |j| {
        j.done == 1
    });
    let folder = data_folder(&env.core, &job.library);
    assert!(import_mark(&folder).is_some());
    std::os::unix::fs::symlink(&memory, &list).unwrap();
    env.core.close_all();
    let stopped = job_of(&env.core, job.id);
    assert_eq!(stopped.state, JobState::Failed, "{stopped:?}");
    assert_eq!(
        stopped.message.as_deref(),
        Some(ryn_api::fault::Fault::DiskError.message().as_str())
    );
    assert!(list.symlink_metadata().unwrap().file_type().is_symlink());
    assert!(env.core.handed_imports().is_err());
    assert_eq!(
        import_mark(&folder),
        None,
        "the next start removes the books that arrived"
    );
}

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

#[test]
fn a_list_with_a_job_of_a_newer_version_stays() {
    a_list_of_a_newer_version_stays("a kind of work", |handed| {
        handed[0]["work"] = serde_json::json!({ "transcribe": { "voice": "Ava" } });
    });
    a_list_of_a_newer_version_stays("a state", |handed| {
        handed[0]["job"]["state"] = "paused".into();
    });
    a_list_of_a_newer_version_stays("a step", |handed| {
        handed[0]["job"]["step"] = serde_json::json!({ "proofreading": 2 });
    });
}

fn a_list_of_a_newer_version_stays(newer_part: &str, edit: impl Fn(&mut serde_json::Value)) {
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
        "{newer_part}: {jobs:?}"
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
        "{newer_part}: the list shows in no job, or twice: {jobs:?}"
    );
    assert_eq!(
        std::fs::read(&list).unwrap(),
        newer,
        "{newer_part}: the list changed"
    );
    assert!(server.handed_imports().is_err(), "{newer_part}");
    assert!(import_mark(&folder).is_some(), "{newer_part}");
    drop(server);
    let again = holder(&env);
    assert!(
        again.libraries().unwrap().iter().any(|l| l.id == lib),
        "{newer_part}: the start undid an import that waits in the list"
    );
    assert_eq!(
        std::fs::read(&list).unwrap(),
        newer,
        "{newer_part}: the list changed"
    );
}
