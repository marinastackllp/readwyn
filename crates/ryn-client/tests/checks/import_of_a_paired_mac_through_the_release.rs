use std::time::Instant;

use ryn_api::calls::*;
use ryn_api::{BookQuery, ImportInto, Job, JobId, JobState, Level};
use ryn_core::Core;

use crate::one_computer::WAIT;
use crate::two_computers::Computer;

fn wait_for(core: &Core, id: JobId, what: &str, ready: impl Fn(&Job) -> bool) -> Job {
    let deadline = Instant::now() + WAIT;
    loop {
        let jobs = core.jobs().unwrap();
        let job = jobs.into_iter().find(|job| job.id == id);
        let job = job.expect("the job is in the list");
        if ready(&job) {
            return job;
        }
        assert!(Instant::now() < deadline, "{what}: {job:?}");
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

#[test]
fn an_import_of_a_paired_mac_goes_on_after_the_release() {
    const BOOKS: [u64; 3] = [1, 3, 7];
    let (mut a, b) = (Computer::new(), Computer::new());
    let library = a.client.create_library("Books").unwrap().id;
    b.pair_with(&a, Level::Admin);
    let source = b.paths().home.join("Calibre Library");
    ryn_fixtures::calibre::write_standard_books(&source, &BOOKS);
    a.server.core().hold_jobs(true);
    a.server.core().let_jobs_take(1);
    let into = ImportInto::Library(library.clone());
    let job = b.client.start_import(Some(source), &into, &[]).unwrap().id;
    wait_for(a.server.core(), job, "no first book", |job| job.done == 1);

    a.start_again();
    let core = a.server.core();
    let ended = wait_for(core, job, "no end", |job| job.state != JobState::Running);
    assert_eq!(ended.state, JobState::Done, "{ended:?}");
    let rows = core.list_books(&library, &BookQuery::default()).unwrap();
    let mut ids: Vec<u64> = rows.into_iter().map(|row| row.id.0).collect();
    ids.sort_unstable();
    assert_eq!(ids, BOOKS, "each book is in once, with its ID of calibre");
}
