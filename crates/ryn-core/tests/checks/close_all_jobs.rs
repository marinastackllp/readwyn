use std::time::{Duration, Instant};

use crate::support::Env;
use ryn_api::calls::*;
use ryn_api::{
    BookId, BookQuery, ImportInto, JobId, JobState, SmartCondition, SmartField, SmartMatch,
    SmartRule, SmartRules,
};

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
    env.calibre_books(&[BookId(1), BookId(3)]);
    let mine = env.core.ensure_a_library().unwrap().unwrap();
    env.core
        .save_smart_shelf(&mine.id, None, "To read soon", &rules("to-read"))
        .unwrap();

    env.core.hold_jobs(true);
    let job = env
        .core
        .start_import(None, &ImportInto::Library(mine.id.clone()), &[])
        .unwrap();

    env.core.close_all();
    let server = Env::core_with(&env.paths, &env.http, &env.secrets);
    server.continue_handed_jobs();
    server.list_books(&mine.id, &BookQuery::default()).unwrap();
    // An import that still ran in the app would write into the library of the server now.
    env.core.hold_jobs(false);
    let state = finished(&server, job.id);
    assert_eq!(state, JobState::Done, "the import went on in the server");

    server
        .save_smart_shelf(&mine.id, None, "Long reads", &rules("currently-reading"))
        .unwrap();
    let rows = server.list_books(&mine.id, &BookQuery::default()).unwrap();
    let review = "A quiet masterpiece.";
    assert_eq!(rows.len(), 2);
    let book = rows[1].id;
    server
        .set_review(&mine.id, book, Some(review.into()))
        .unwrap();
    assert_eq!(
        server.book(&mine.id, book).unwrap().review.as_deref(),
        Some(review),
        "the review that I wrote through the server is lost: the import that ran through the \
         switch to Readwyn server wrote the same sequence numbers"
    );
    assert_eq!(
        shelf_names(&server, &mine.id),
        ["Long reads", "To read soon"],
        "the smart shelf that I saved through the server is lost"
    );

    drop(server);
    let server = Env::core_with(&env.paths, &env.http, &env.secrets);
    assert_eq!(
        server.book(&mine.id, book).unwrap().review.as_deref(),
        Some(review),
        "the review is lost after a restart of the server"
    );
    assert_eq!(
        shelf_names(&server, &mine.id),
        ["Long reads", "To read soon"],
        "the smart shelf is lost after a restart of the server"
    );
}
