//! "Import from calibre" runs as a job. When the user turns on "Readwyn server", the app
//! gives the libraries to the background server (`Client::hand_over_to_agent`:
//! `Core::close_all`, then the server releases the lock). `Core::close_all` waits until
//! the running jobs end, so no job keeps a log writer of a library that the background
//! server opens. Else the two writers give the same sequence numbers to different
//! records, and the changes of the user are lost.

#[path = "../support/mod.rs"]
mod support;

use std::time::{Duration, Instant};

use ryn_api::calls::*;
use ryn_api::{
    BookQuery, ImportInto, JobId, JobState, SmartCondition, SmartField, SmartMatch, SmartRule,
    SmartRules,
};
use support::Env;

fn finished(core: &ryn_core::Core, id: JobId) -> JobState {
    let deadline = Instant::now() + Duration::from_secs(50);
    loop {
        let job = core
            .jobs()
            .unwrap()
            .into_iter()
            .find(|j| j.id == id)
            .expect("the job is listed");
        if job.state != JobState::Running {
            return job.state;
        }
        assert!(Instant::now() < deadline, "the job did not finish: {job:?}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn rules(status: &str) -> SmartRules {
    SmartRules {
        matching: SmartMatch::All,
        rules: vec![SmartRule {
            field: SmartField::Status,
            condition: SmartCondition::Is,
            value: status.into(),
        }],
    }
}

fn shelf_names(core: &ryn_core::Core, library: &ryn_api::LibraryId) -> Vec<String> {
    let mut names: Vec<String> = core
        .facets(library)
        .unwrap()
        .smart_shelves
        .into_iter()
        .map(|s| s.name)
        .collect();
    names.sort();
    names
}

#[test]
fn changes_after_turning_on_the_server_during_an_import_are_kept() {
    let env = Env::new();
    env.calibre_library();
    let mine = env.core.ensure_a_library().unwrap().unwrap();
    // The user saved a smart shelf in the empty library: its log has a segment.
    env.core
        .save_smart_shelf(&mine.id, None, "To read soon", &rules("to-read"))
        .unwrap();

    // "Import from calibre" into the library. The job waits before its first book.
    env.core.hold_jobs(true);
    let job = env
        .core
        .start_import(None, &ImportInto::Library(mine.id.clone()), &[])
        .unwrap();

    let server = std::thread::scope(|scope| {
        let app = &env.core;
        // The import goes on a moment later. (A release from another thread: a fix that
        // makes `close_all` wait for the jobs does not wait for ever.)
        scope.spawn(move || {
            std::thread::sleep(Duration::from_secs(1));
            app.hold_jobs(false);
        });
        // The user turns on "Readwyn server": `Client::hand_over_to_agent` calls
        // `Server::release` and then `Core::close_all`.
        env.core.close_all();
        // The background server takes the libraries: a core of its own on the same
        // folders. The import goes on there (`Server::with_lock`). The window of the app
        // lists the library through it.
        let server = Env::core_with(&env.paths, &env.http, &env.secrets);
        server.continue_handed_jobs();
        server.list_books(&mine.id, &BookQuery::default()).unwrap();
        server
    });
    let state = finished(&server, job.id);
    assert_eq!(state, JobState::Done, "the import went on in the server");

    // After the import, the user goes on with the library through the server.
    server
        .save_smart_shelf(&mine.id, None, "Long reads", &rules("currently-reading"))
        .unwrap();
    let rows = server.list_books(&mine.id, &BookQuery::default()).unwrap();
    let review = "A quiet masterpiece.";
    let reviewed = rows.last().map(|row| row.id);
    if let Some(book) = reviewed {
        server
            .set_review(&mine.id, book, Some(review.into()))
            .unwrap();
        assert_eq!(
            server.book(&mine.id, book).unwrap().review.as_deref(),
            Some(review),
            "the review that I wrote through the server is lost: the import that ran \
             through the switch to Readwyn server wrote the same sequence numbers"
        );
    }
    assert_eq!(
        shelf_names(&server, &mine.id),
        ["Long reads", "To read soon"],
        "the smart shelf that I saved through the server is lost"
    );

    // The background server starts again (for example at the next login).
    drop(server);
    let server = Env::core_with(&env.paths, &env.http, &env.secrets);
    if let Some(book) = reviewed {
        assert_eq!(
            server.book(&mine.id, book).unwrap().review.as_deref(),
            Some(review),
            "the review is lost after a restart of the server"
        );
    }
    assert_eq!(
        shelf_names(&server, &mine.id),
        ["Long reads", "To read soon"],
        "the smart shelf is lost after a restart of the server"
    );
}
