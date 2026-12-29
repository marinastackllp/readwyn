use std::time::{Duration, Instant};

use crate::support::Env;
use ryn_api::calls::*;
use ryn_api::{BookId, BookQuery, ErrorKind, ImportInto, Job, JobId, JobKind, JobState, LibraryId};

fn when(env: &Env, id: JobId, what: &str, ready: impl Fn(&Job) -> bool) -> Job {
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        let jobs = env.core.jobs().unwrap();
        let job = jobs.into_iter().find(|j| j.id == id);
        let job = job.expect("the job is listed");
        if ready(&job) {
            return job;
        }
        assert!(Instant::now() < deadline, "{what}: {job:?}");
        std::thread::sleep(Duration::from_millis(1));
    }
}

fn finished(env: &Env, id: JobId) -> Job {
    when(env, id, "the job did not finish", |j| {
        j.state != JobState::Running
    })
}

fn books(env: &Env, library: &LibraryId) -> usize {
    env.core
        .list_books(library, &BookQuery::default())
        .unwrap()
        .len()
}

fn bytes_of_the_files_and_covers(folder: &std::path::Path) -> u64 {
    std::fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| !path.ends_with("metadata.db"))
        .map(|path| match path.is_dir() {
            true => bytes_of_the_files_and_covers(&path),
            false => path.metadata().unwrap().len(),
        })
        .sum()
}

#[test]
fn a_scan_counts_the_books_and_the_bytes_and_estimates_the_time() {
    let env = Env::new();
    let source = env.calibre_library();
    let scan = env.core.scan_calibre(None).unwrap();
    assert_eq!(scan.source, source);
    assert_eq!(scan.books, 8);
    assert_eq!(scan.bytes, bytes_of_the_files_and_covers(&source));
    assert!(scan.seconds > 0);
    let empty = env.dir.path().join("not-a-library");
    std::fs::create_dir_all(&empty).unwrap();
    assert_eq!(
        env.core.scan_calibre(Some(empty)).unwrap_err().kind,
        ErrorKind::NotFound
    );
    assert!(env.core.libraries().unwrap().is_empty());
}

#[test]
fn a_metadata_db_that_does_not_read_gives_a_message_without_the_words_of_sqlite() {
    let env = Env::new();
    let source = env.dir.path().join("Old books");
    std::fs::create_dir_all(&source).unwrap();
    let database = source.join("metadata.db");
    for bytes in ["this is no database", ""] {
        std::fs::write(&database, bytes).unwrap();
        let error = env.core.scan_calibre(Some(source.clone())).unwrap_err();
        assert_eq!(
            error.message,
            "Old books cannot be read: its file metadata.db is damaged or is not a calibre \
             database. Open the library in calibre to check it, or choose another folder."
        );
    }

    let file = std::fs::File::create(&database).unwrap();
    file.set_len((4 << 30) + 1).unwrap();
    let error = env.core.scan_calibre(Some(source)).unwrap_err();
    assert_eq!(
        error.message,
        "Old books cannot be imported: its file metadata.db holds more data than Readwyn can \
         read. Open the library in calibre to check it, or choose another folder."
    );
}

#[test]
fn an_import_runs_as_a_job_into_a_new_library_with_its_name() {
    let books_to_import = [BookId(1), BookId(2), BookId(9)];
    let env = Env::new();
    env.calibre_books(&books_to_import);
    let job = env
        .core
        .start_import(None, &ImportInto::NewLibrary("Fiction archive".into()), &[])
        .unwrap();
    assert_eq!(job.kind, JobKind::Import);
    assert_eq!(job.total, 3);
    let library = env.core.libraries().unwrap();
    assert_eq!(library.len(), 1);
    assert_eq!(library[0].name, "Fiction archive");
    assert_eq!(job.library, library[0].id);
    let done = finished(&env, job.id);
    assert_eq!(done.state, JobState::Done, "{done:?}");
    assert_eq!((done.done, done.total, done.percent), (3, 3, 100));
    assert_eq!(done.seconds_left, Some(0));
    assert_eq!(books(&env, &job.library), 3);
    let other = Env::new();
    let whole = other.imported_books(&books_to_import);
    let files = |env: &Env, library: &LibraryId| {
        env.core
            .list_books(library, &BookQuery::default())
            .unwrap()
            .into_iter()
            .map(|row| {
                let detail = env.core.book(library, row.id).unwrap();
                let files: Vec<_> = detail
                    .files
                    .iter()
                    .map(|f| (f.format, f.content_hash.clone(), f.converted_from.clone()))
                    .collect();
                (row.id, files)
            })
            .collect::<Vec<_>>()
    };
    let by_job = files(&env, &job.library);
    assert!(by_job.iter().any(|(_, f)| f.iter().any(|f| f.2.is_some())));
    assert_eq!(by_job, files(&other, &whole));
}

#[test]
fn an_import_goes_into_a_library_that_never_had_a_book() {
    let env = Env::new();
    env.calibre_books(&[BookId(1), BookId(7)]);
    let mine = env.core.ensure_a_library().unwrap().unwrap();
    let job = env
        .core
        .start_import(None, &ImportInto::Library(mine.id.clone()), &[])
        .unwrap();
    assert_eq!(job.library, mine.id);
    assert_eq!(finished(&env, job.id).state, JobState::Done);
    assert_eq!(books(&env, &mine.id), 2);
    assert_eq!(env.core.libraries().unwrap().len(), 1);
    let dune = env.core.book(&mine.id, BookId(1)).unwrap();
    assert_eq!(dune.row.title, "Dune");
    assert_eq!(dune.origin, ryn_api::BookOrigin::Calibre { book: 1 });
}

#[test]
fn an_import_into_a_library_that_is_not_there_is_refused() {
    let env = Env::new();
    env.calibre_books(&[BookId(7)]);
    let into = ImportInto::Library(LibraryId("nope".into()));
    let error = env.core.start_import(None, &into, &[]).unwrap_err();
    assert_eq!(error.kind, ErrorKind::NotFound);
}

#[test]
fn an_import_of_a_folder_that_is_not_a_calibre_library_makes_no_library() {
    let env = Env::new();
    let empty = env.dir.path().join("not-a-library");
    std::fs::create_dir_all(&empty).unwrap();
    assert!(
        env.core
            .start_import(Some(empty), &ImportInto::NewLibrary("X".into()), &[])
            .is_err()
    );
    assert!(env.core.libraries().unwrap().is_empty());
}

#[test]
fn a_stopped_import_keeps_the_books_that_arrived() {
    let env = Env::new();
    env.calibre_books(&[BookId(1), BookId(3), BookId(7)]);
    env.core.hold_jobs(true);
    env.core.let_jobs_take(1);
    let job = env
        .core
        .start_import(None, &ImportInto::NewLibrary("Calibre".into()), &[])
        .unwrap();
    let running = when(&env, job.id, "the first book did not arrive", |j| {
        j.done == 1
    });
    assert_eq!(running.state, JobState::Running);
    assert_eq!(
        env.core.start_compact(&job.library).unwrap_err().kind,
        ErrorKind::Invalid
    );
    env.core.stop_job(job.id).unwrap();
    env.core.hold_jobs(false);
    let stopped = finished(&env, job.id);
    assert_eq!(stopped.state, JobState::Stopped);
    assert_eq!(stopped.done, 1);
    assert_eq!(books(&env, &job.library), 1);
    assert_eq!(
        env.core.stop_job(JobId(9_999)).unwrap_err().kind,
        ErrorKind::NotFound
    );
}

#[test]
fn a_compaction_runs_as_a_job_and_a_stopped_one_changes_nothing() {
    let env = Env::new();
    let lib = env.imported_books(&[BookId(3), BookId(7)]);
    env.core.remove_book(&lib, BookId(3)).unwrap();
    env.core.hold_jobs(true);
    let job = env.core.start_compact(&lib).unwrap();
    assert_eq!(job.kind, JobKind::Compact);
    env.core.stop_job(job.id).unwrap();
    env.core.hold_jobs(false);
    assert_eq!(finished(&env, job.id).state, JobState::Stopped);
    let stats = env.core.library_stats(&lib).unwrap();
    assert_eq!(stats.removed_books, 1);
    assert_eq!(stats.compacted_at, None);

    let job = env.core.start_compact(&lib).unwrap();
    let done = finished(&env, job.id);
    assert_eq!(done.state, JobState::Done, "{done:?}");
    assert_eq!(done.percent, 100);
    let stats = env.core.library_stats(&lib).unwrap();
    assert_eq!(stats.removed_books, 0);
    assert!(stats.compacted_at.is_some());
    let jobs: Vec<Job> = env
        .core
        .jobs()
        .unwrap()
        .into_iter()
        .filter(|j| j.kind == JobKind::Compact)
        .collect();
    assert_eq!(jobs.len(), 2);
    assert!(jobs[0].id < jobs[1].id);
}

/// The app starts its core before it takes the libraries.
#[test]
fn the_next_process_gives_no_id_that_an_earlier_one_gave() {
    let mut env = Env::new();
    let next = Env::core_with(&env.paths, &env.http, &env.secrets);
    let lib = env.core.create_library("Home").unwrap().id;
    let first = env.core.start_compact(&lib).unwrap();
    finished(&env, first.id);
    env.core.close_all();
    env.core = next;
    env.core.hold_libraries();
    let second = env.core.start_compact(&lib).unwrap();
    assert!(second.id > first.id, "{:?}, {:?}", first.id, second.id);
    let error = env.core.stop_job(first.id).unwrap_err();
    assert_eq!(error.kind, ErrorKind::NotFound);
}

#[test]
fn a_compaction_job_whose_commit_file_does_not_go_warns() {
    let env = Env::new();
    let lib = env.core.create_library("Home").unwrap().id;
    let data = env.core.libraries().unwrap()[0].data_folder.clone();
    env.core.library_stats(&lib).unwrap();
    std::fs::create_dir_all(data.join("log/compaction.commit/held")).unwrap();
    let job = env.core.start_compact(&lib).unwrap();
    let done = finished(&env, job.id);
    assert_eq!(done.state, JobState::Done, "{done:?}");
    assert_eq!(done.warnings.len(), 1, "{done:?}");
    assert!(env.core.library_stats(&lib).unwrap().compacted_at.is_some());
}
