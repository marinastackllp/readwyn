use std::fs;
use std::path::Path;
use std::sync::atomic::Ordering;

use ryn_add::import_marks::import_marked;
use ryn_api::calls::*;
use ryn_api::{BookId, BookQuery, ImportInto, JobKind, JobState, LibraryId};

use super::Jobs;
use crate::lock_store;
use crate::test_support::{core as start, wait_until, write_calibre_books};

fn end_the_process_of_the_import(folder: &Path) {
    let path = folder.join(crate::config::LIBRARY_FILE);
    let mut file: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    file.as_object_mut().unwrap().remove("importer");
    fs::write(&path, file.to_string()).unwrap();
}

#[test]
fn the_books_that_arrived_stay_if_the_process_ends_inside_the_book_after_a_stop() {
    let dir = tempfile::tempdir().unwrap();
    let app = start(dir.path());
    let source = dir.path().join("Calibre Library");
    write_calibre_books(&source, &[BookId(1), BookId(7)]);
    app.hold_jobs(true);
    app.let_jobs_take(1);
    let into = ImportInto::NewLibrary("Calibre".into());
    let job = app.start_import(Some(source), &into, &[]).unwrap();
    wait_until("the first book arrives", || {
        app.jobs().unwrap()[0].done == 1
    });
    let folder = app.library(&job.library).unwrap().data_folder;

    let store = app.store(&job.library).unwrap();
    let busy = lock_store(&store).unwrap();
    app.let_jobs_take(1);
    wait_until("the import goes to its second book", || {
        app.jobs.hold.state.lock().steps == 0
    });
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
