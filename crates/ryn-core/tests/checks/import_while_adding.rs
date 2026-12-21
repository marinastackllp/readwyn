//! A book that the reader adds while a calibre import runs into the same library.

#[path = "../support/mod.rs"]
mod support;

use std::time::{Duration, Instant};

use ryn_api::calls::*;
use ryn_api::{BookQuery, ImportInto, Job, JobId, JobState};
use ryn_fixtures::books::{self, BookSpec};
use support::Env;

fn finished(env: &Env, id: JobId) -> Job {
    let deadline = Instant::now() + Duration::from_secs(50);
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

#[test]
fn a_book_added_while_an_import_runs_stays_a_book_of_its_own() {
    let env = Env::new();
    env.calibre_library();
    // The import waits before its first book, as a long import waits between books.
    env.core.hold_jobs(true);
    let job = env
        .core
        .start_import(None, &ImportInto::NewLibrary("Calibre".into()), &[])
        .unwrap();
    let lib = job.library.clone();

    // While the import runs, the reader adds a book of their own to that library
    // (features.md row 1: "the user can read, sync, and close the window while it runs";
    // row 4: "Add books").
    let file = env.file(
        "middlemarch.epub",
        &books::epub(&BookSpec::new("Middlemarch", "George Eliot")),
    );
    let added = env.core.add_books(&lib, &[file]).unwrap().added[0];
    assert_eq!(env.core.book(&lib, added).unwrap().row.title, "Middlemarch");

    env.core.hold_jobs(false);
    let done = finished(&env, job.id);
    assert_eq!(done.state, JobState::Done, "{done:?}");

    let rows = env.core.list_books(&lib, &BookQuery::default()).unwrap();
    let titles: Vec<&str> = rows.iter().map(|r| r.title.as_str()).collect();
    assert!(
        titles.contains(&"Middlemarch"),
        "the book that the reader added during the import is gone; the import gave \
         its calibre book the same book ID ({}) and replaced it. Titles now: {titles:?}",
        added.0
    );
    // The 8 books of the calibre library and the added book.
    assert_eq!(rows.len(), 9, "titles: {titles:?}");
    assert_eq!(
        env.core.book(&lib, added).unwrap().row.title,
        "Middlemarch",
        "the book ID of the added book now names an imported book"
    );
}
