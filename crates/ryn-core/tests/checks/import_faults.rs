use std::time::{Duration, Instant};

use crate::support::Env;
use ryn_api::calls::*;
use ryn_api::{BookId, BookQuery, ImportInto, Job, JobId, JobState, LibraryId};

fn finished(env: &Env, id: JobId) -> Job {
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        let job = env
            .core
            .jobs()
            .unwrap()
            .into_iter()
            .find(|j| j.id == id)
            .expect("the job is listed");
        if job.state != JobState::Running {
            return job;
        }
        assert!(Instant::now() < deadline, "the job did not finish: {job:?}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn data_folder(env: &Env, library: &LibraryId) -> std::path::PathBuf {
    env.core
        .libraries()
        .unwrap()
        .into_iter()
        .find(|l| &l.id == library)
        .unwrap()
        .data_folder
}

#[test]
fn an_import_whose_calibre_folder_goes_away_stops_with_its_message() {
    let env = Env::new();
    let source = env.calibre_books(&[BookId(1), BookId(3)]);
    env.core.hold_jobs(true);
    let job = env
        .core
        .start_import(None, &ImportInto::NewLibrary("Calibre".into()), &[])
        .unwrap();
    let away = source.with_extension("away");
    std::fs::rename(&source, &away).unwrap();
    env.core.hold_jobs(false);
    let ended = finished(&env, job.id);
    assert_eq!(ended.state, JobState::Failed, "{ended:?}");
    assert_eq!(
        ended.message.as_deref(),
        Some(ryn_text::text!("fault-folder-gone")),
        "{ended:?}"
    );
    let rows = env
        .core
        .list_books(&job.library, &BookQuery::default())
        .unwrap();
    assert_eq!(rows.len(), ended.done as usize);
    for row in rows {
        let detail = env.core.book(&job.library, row.id).unwrap();
        assert!(
            !detail.files.is_empty(),
            "book {} arrived without its files",
            row.id
        );
    }
    std::fs::rename(&away, &source).unwrap();
}

#[cfg(unix)]
#[test]
fn an_import_of_a_book_file_without_permission_gives_its_message() {
    use std::os::unix::fs::PermissionsExt;
    let env = Env::new();
    let source = env.calibre_books(&[BookId(1), BookId(3)]);
    let file = source.join("Jane Austen/Emma (3)/Emma - Jane Austen.epub");
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o000)).unwrap();
    if std::fs::File::open(&file).is_ok() {
        ryn_test_rules::skip("the test runs as the superuser, who reads a file without permission");
        return;
    }
    let error = env.core.import_calibre(None).unwrap_err();
    assert_eq!(error.message, ryn_text::text!("fault-no-access"));
    assert!(
        env.core.libraries().unwrap().is_empty(),
        "a failed import left its library"
    );
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).unwrap();
    let again = env.core.import_calibre(None).unwrap();
    assert_eq!(again.library.name, "Calibre Library");
}

#[test]
fn an_import_whose_library_folder_goes_away_stops_and_does_not_make_it_again() {
    let env = Env::new();
    env.calibre_books(&[BookId(1), BookId(3)]);
    env.core.hold_jobs(true);
    let job = env
        .core
        .start_import(None, &ImportInto::NewLibrary("Calibre".into()), &[])
        .unwrap();
    let folder = data_folder(&env, &job.library);
    let away = folder.with_extension("away");
    std::fs::rename(&folder, &away).unwrap();
    env.core.hold_jobs(false);
    let ended = finished(&env, job.id);
    assert_eq!(ended.state, JobState::Failed, "{ended:?}");
    let message = ended.message.clone().unwrap_or_default();
    assert!(
        message == ryn_text::text!("fault-folder-gone")
            || message == ryn_text::text!("fault-file-gone"),
        "{ended:?}"
    );
    env.core.close_all();
    assert!(!folder.exists(), "the app made the library folder again");
    std::fs::rename(&away, &folder).unwrap();
    assert_eq!(
        env.core
            .list_books(&job.library, &BookQuery::default())
            .unwrap()
            .len(),
        ended.done as usize
    );
}

#[cfg(unix)]
#[test]
fn an_import_of_a_call_whose_mark_does_not_go_never_shows_as_done() {
    use std::os::unix::fs::PermissionsExt;
    let env = Env::new();
    let source = env.calibre_books(&[BookId(1), BookId(3)]);
    env.core.hold_jobs(true);
    env.core.let_jobs_take(1);
    std::thread::scope(|scope| {
        let import = scope.spawn(|| env.core.import_calibre(Some(source.clone())));
        let deadline = Instant::now() + Duration::from_secs(60);
        let job = loop {
            let job = env.core.jobs().unwrap().into_iter().next();
            if let Some(job) = job.filter(|j| j.done == 1) {
                break job;
            }
            assert!(Instant::now() < deadline, "the first book did not arrive");
            std::thread::sleep(Duration::from_millis(10));
        };
        let folder = data_folder(&env, &job.library);
        std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o500)).unwrap();
        let writable = std::fs::write(folder.join("probe"), b"").is_ok();
        env.core.hold_jobs(false);
        let result = import.join().unwrap();
        std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o700)).unwrap();
        if writable {
            ryn_test_rules::skip("the test runs as the superuser, who writes every folder");
            return;
        }
        let error = result.unwrap_err();
        assert_eq!(error.message, ryn_api::fault::Fault::NoAccess.message());
        let listed = env.core.jobs().unwrap();
        let ended = listed.iter().find(|j| j.id == job.id);
        assert!(
            ended.is_none_or(|j| j.state != JobState::Done),
            "{ended:?} ({error:?})"
        );
    });
}

#[cfg(unix)]
#[test]
fn a_stopped_import_of_a_call_whose_removal_fails_keeps_its_mark() {
    use std::os::unix::fs::PermissionsExt;
    let env = Env::new();
    let source = env.calibre_books(&[BookId(1), BookId(3)]);
    env.core.hold_jobs(true);
    env.core.let_jobs_take(1);
    let (job, folder, writable) = std::thread::scope(|scope| {
        let import = scope.spawn(|| env.core.import_calibre(Some(source.clone())));
        let deadline = Instant::now() + Duration::from_secs(60);
        let job = loop {
            let job = env.core.jobs().unwrap().into_iter().next();
            if let Some(job) = job.filter(|j| j.done == 1) {
                break job;
            }
            assert!(Instant::now() < deadline, "the first book did not arrive");
            std::thread::sleep(Duration::from_millis(10));
        };
        let folder = data_folder(&env, &job.library);
        let app = env.paths.app_support.clone();
        std::fs::set_permissions(&app, std::fs::Permissions::from_mode(0o500)).unwrap();
        let writable = std::fs::write(app.join("probe"), b"").is_ok();
        env.core.stop_job(job.id).unwrap();
        env.core.hold_jobs(false);
        assert!(import.join().unwrap().is_err());
        std::fs::set_permissions(&app, std::fs::Permissions::from_mode(0o700)).unwrap();
        (job, folder, writable)
    });
    if writable {
        ryn_test_rules::skip("the test runs as the superuser, who writes every folder");
        return;
    }
    let identity = std::fs::read_to_string(folder.join("library.json")).unwrap();
    assert!(identity.contains("\"importing\": true"), "{identity}");
    let mut file: serde_json::Value = serde_json::from_str(&identity).unwrap();
    let mut ended = std::process::Command::new("true").spawn().unwrap();
    file["importer"] = ended.id().into();
    ended.wait().unwrap();
    std::fs::write(folder.join("library.json"), file.to_string()).unwrap();
    let next = Env::core_with(&env.paths, &env.http, &env.secrets);
    next.hold_libraries();
    assert!(
        next.libraries()
            .unwrap()
            .iter()
            .all(|l| l.id != job.library),
        "the next start keeps a half import"
    );
}

#[cfg(unix)]
#[test]
fn an_import_of_a_call_whose_library_does_not_open_leaves_no_library() {
    use std::os::unix::fs::PermissionsExt;
    let env = Env::new();
    let source = env.calibre_books(&[BookId(3)]);
    let caches = env.paths.cache_root.clone();
    std::fs::create_dir_all(&caches).unwrap();
    std::fs::set_permissions(&caches, std::fs::Permissions::from_mode(0o500)).unwrap();
    let writable = std::fs::write(caches.join("probe"), b"").is_ok();
    let result = env.core.import_calibre(Some(source));
    std::fs::set_permissions(&caches, std::fs::Permissions::from_mode(0o700)).unwrap();
    if writable {
        ryn_test_rules::skip("the test runs as the superuser, who writes every folder");
        return;
    }
    let error = result.unwrap_err();
    assert_eq!(error.message, ryn_api::fault::Fault::NoAccess.message());
    assert!(env.core.libraries().unwrap().is_empty());
}
