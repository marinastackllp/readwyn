//! An import counts the books with problems apart from the problems: one book with a missing
//! file and a missing cover has two warnings, and it is one book with problems.

#[path = "../support/mod.rs"]
mod support;

use std::time::{Duration, Instant};

use ryn_api::calls::*;
use ryn_api::{ImportInto, Job, JobId, JobState};
use support::Env;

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

fn import(env: &Env) -> Job {
    let job = env
        .core
        .start_import(None, &ImportInto::NewLibrary("Calibre".into()), &[])
        .unwrap();
    let done = finished(env, job.id);
    assert_eq!(done.state, JobState::Done, "{done:?}");
    done
}

#[test]
fn an_import_counts_each_book_with_problems_once() {
    let whole = Env::new();
    whole.calibre_library();
    let before = import(&whole);

    // The EPUB file and the cover of "Dune" (book 1) are gone from the calibre library.
    let env = Env::new();
    let dune = env.calibre_library().join("Frank Herbert/Dune (1)");
    std::fs::remove_file(dune.join("Dune - Frank Herbert.epub")).unwrap();
    std::fs::remove_file(dune.join("cover.jpg")).unwrap();
    let after = import(&env);

    assert_eq!(
        after.warnings.len(),
        before.warnings.len() + 2,
        "a warning for the file and a warning for the cover: {:?}",
        after.warnings
    );
    assert_eq!(
        after.problem_books,
        before.problem_books + 1,
        "the two warnings of Dune count as one book with problems: {:?}",
        after.warnings
    );
}
