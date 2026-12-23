//! An import job into a new library whose mark does not go at its end (a full disk, a data
//! folder that became read-only: `library.json` does not write). The library stays in the
//! list, and the user goes on with it. The next start never removes it (`docs/storage.md`,
//! "Faults of the computer"): the mark goes at the next call of the library that can write
//! it, or at its close, and no change reaches the library before that.

#[path = "../support/mod.rs"]
mod support;

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use ryn_api::calls::*;
use ryn_api::{BookQuery, ImportInto, Job, JobState, LibraryId};
use ryn_fixtures::books::{self, BookSpec};
use support::Env;

/// The job of the list when `ready` holds for it.
fn job_when(env: &Env, ready: impl Fn(&Job) -> bool) -> Job {
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        let job = env.core.jobs().unwrap().into_iter().next().unwrap();
        if ready(&job) {
            return job;
        }
        assert!(
            Instant::now() < deadline,
            "the job does not get on: {job:?}"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// Makes `library.json` of `folder` fail each write, also for the superuser: the file waits
/// beside its place, and a folder with a file is there, which no rename replaces.
fn block_identity(folder: &Path) {
    let identity = folder.join("library.json");
    std::fs::rename(&identity, folder.join("identity-away")).unwrap();
    std::fs::create_dir(&identity).unwrap();
    std::fs::write(identity.join("file"), b"").unwrap();
}

/// `library.json` of `folder` is as before [`block_identity`], and it writes again.
fn free_identity(folder: &Path) {
    let identity = folder.join("library.json");
    std::fs::remove_dir_all(&identity).unwrap();
    std::fs::rename(folder.join("identity-away"), &identity).unwrap();
}

fn titles(core: &ryn_core::Core, library: &LibraryId) -> Vec<String> {
    let rows = core.list_books(library, &BookQuery::default()).unwrap();
    rows.into_iter().map(|row| row.title).collect()
}

/// An import into a new library that brought one book and then stopped, while `library.json`
/// did not write: the job failed, and the file has the mark. It does not write yet.
fn import_with_its_mark(env: &Env) -> (LibraryId, PathBuf) {
    env.calibre_library();
    env.core.hold_jobs(true);
    env.core.let_jobs_take(1);
    let into = ImportInto::NewLibrary("Calibre".into());
    let job = env.core.start_import(None, &into, &[]).unwrap();
    job_when(env, |job| job.done == 1);
    let libraries = env.core.libraries().unwrap();
    let library = libraries.iter().find(|l| l.id == job.library).unwrap();
    let folder = library.data_folder.clone();
    let identity = std::fs::read_to_string(folder.join("library.json")).unwrap();
    assert!(identity.contains("\"importing\": true"), "{identity}");
    block_identity(&folder);
    env.core.stop_job(job.id).unwrap();
    env.core.hold_jobs(false);
    let ended = job_when(env, |job| job.state != JobState::Running);
    assert_eq!(ended.state, JobState::Failed, "{ended:?}");
    (job.library, folder)
}

/// The core of the next start, which takes the libraries (`Server::with_lock`). The process of
/// the import no longer runs then: a mark that is still there names no process, which counts
/// as stopped (`import_stopped`).
fn next_start(env: &Env, folder: &Path) -> ryn_core::Core {
    let path = folder.join("library.json");
    let mut file: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    file.as_object_mut().unwrap().remove("importer");
    std::fs::write(&path, file.to_string()).unwrap();
    let next = Env::core_with(&env.paths, &env.http, &env.secrets);
    next.hold_libraries();
    next
}

/// The data folder goes away during the import, and the user deletes the library. A new library
/// of the same name gets the same folder: it keeps its own `library.json`, so its deletion
/// removes its folder (`docs/storage.md`, "Deletion of a library").
#[test]
fn a_new_library_in_the_folder_of_a_deleted_one_keeps_its_identity() {
    let env = Env::new();
    env.calibre_library();
    env.core.create_library("Other").unwrap();
    env.core.hold_jobs(true);
    let into = ImportInto::NewLibrary("Calibre".into());
    let job = env.core.start_import(None, &into, &[]).unwrap();
    let libraries = env.core.libraries().unwrap();
    let deleted = libraries.into_iter().find(|l| l.id == job.library).unwrap();
    let folder = deleted.data_folder;
    std::fs::rename(&folder, folder.with_extension("away")).unwrap();
    env.core.hold_jobs(false);
    let ended = job_when(&env, |job| job.state != JobState::Running);
    assert_eq!(ended.state, JobState::Failed, "{ended:?}");
    env.core.delete_library(&deleted.id).unwrap();

    let new = env.core.create_library("Calibre").unwrap();
    assert_eq!(new.data_folder, folder);
    let before = std::fs::read_to_string(folder.join("library.json")).unwrap();
    assert!(before.contains(&new.id.0), "{before}");
    assert!(titles(&env.core, &new.id).is_empty());
    let after = std::fs::read_to_string(folder.join("library.json")).unwrap();
    assert_eq!(after, before, "the new library got another identity");
    env.core.delete_library(&new.id).unwrap();
    assert!(!folder.exists(), "the deletion left the folder");
}

/// The app ends without a close (a kill) after the user added a book.
#[test]
fn a_book_that_the_user_adds_after_the_import_is_there_after_a_restart() {
    let env = Env::new();
    let (library, folder) = import_with_its_mark(&env);
    free_identity(&folder);
    let file = env.file(
        "middlemarch.epub",
        &books::epub(&BookSpec::new("Middlemarch", "George Eliot")),
    );
    let report = env.core.add_books(&library, &[file]).unwrap();
    assert_eq!(report.added.len(), 1, "{report:?}");
    let before = titles(&env.core, &library);
    assert_eq!(before.len(), 2, "{before:?}");

    let next = next_start(&env, &folder);
    let listed = next.libraries().unwrap();
    assert!(
        listed.iter().any(|l| l.id == library),
        "the next start removed the library with the book of the user: {listed:?}"
    );
    assert_eq!(titles(&next, &library), before);
}

/// While the mark cannot go, a change of the library fails: the next start would remove it
/// with the library. The lists still show, and the change works when the file writes again.
#[test]
fn a_change_fails_while_the_mark_cannot_go() {
    let env = Env::new();
    let (library, folder) = import_with_its_mark(&env);
    let rows = env.core.list_books(&library, &BookQuery::default());
    let book = rows.unwrap()[0].id;
    let before = env.core.book(&library, book).unwrap().row.rating;
    let error = env
        .core
        .set_rating(&library, book, Some(3))
        .expect_err("the change went into a library that the next start removes");
    assert_eq!(error.kind, ryn_api::ErrorKind::Io, "{error:?}");
    assert_eq!(env.core.book(&library, book).unwrap().row.rating, before);

    free_identity(&folder);
    env.core.set_rating(&library, book, Some(3)).unwrap();
    let next = next_start(&env, &folder);
    assert_eq!(next.book(&library, book).unwrap().row.rating, Some(3));
}

/// The user frees the disk and quits, with no other call: the books that arrived stay.
#[test]
fn the_books_that_arrived_stay_after_a_quit() {
    let env = Env::new();
    let (library, folder) = import_with_its_mark(&env);
    free_identity(&folder);
    env.core.release_libraries();
    let next = next_start(&env, &folder);
    let listed = next.libraries().unwrap();
    assert!(
        listed.iter().any(|l| l.id == library),
        "the next start removed the books that arrived: {listed:?}"
    );
    assert_eq!(titles(&next, &library).len(), 1);
}
