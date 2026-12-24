use std::sync::Mutex;

use ryn_api::{JobId, JobKind, JobState, PartialBackend};

use super::tests::info;
use super::*;
use crate::import::actions;

#[derive(Default)]
struct Server {
    jobs: Mutex<Vec<Job>>,
    unseen: Mutex<UnseenImports>,
}

impl PartialBackend for Server {
    fn start_import(&self, _: Option<PathBuf>, into: &ImportInto, _: &[BookId]) -> ApiResult<Job> {
        let ImportInto::Library(library) = into else {
            panic!("the tests import into a library");
        };
        let mut jobs = self.jobs.lock().unwrap();
        let job = Job::running(JobId(jobs.len() as u64 + 1), JobKind::Import, library, 10);
        jobs.push(job.clone());
        Ok(job)
    }

    fn jobs(&self) -> ApiResult<Vec<Job>> {
        Ok(self.jobs.lock().unwrap().clone())
    }

    fn unseen_imports(&self) -> ApiResult<UnseenImports> {
        Ok(self.unseen.lock().unwrap().clone())
    }

    fn note_import(&self, job: &Job) -> ApiResult<()> {
        let mut unseen = self.unseen.lock().unwrap();
        if job.state == JobState::Running {
            unseen.insert(job.library.clone(), job.id);
        } else {
            unseen.remove(&job.library);
        }
        Ok(())
    }
}

impl Server {
    fn start(&self) {
        let request = ImportRequest {
            source: PathBuf::from("/calibre"),
            into: ImportInto::Library(home()),
            skip: Vec::new(),
        };
        actions::start_import(self, request).unwrap();
    }

    fn end(&self, state: JobState) {
        for job in self.jobs.lock().unwrap().iter_mut() {
            job.done = 7;
            job.problem_books = 1;
            job.end(state, Some("The disk is full.".into()));
        }
    }
}

fn home() -> LibraryId {
    LibraryId("home".into())
}

fn window() -> ViewState {
    let mut state = ViewState::default();
    state.library.libraries = vec![info("home", "Home")];
    state.library.current = Some(home());
    state
}

fn look(state: &mut ViewState, server: &Server) -> JobsApplied {
    let found = actions::poll_jobs(server, state.jobs_request());
    let applied = state.apply_jobs_found(found, false);
    actions::note_seen_imports(server, &applied.imports_seen).unwrap();
    applied
}

#[test]
fn a_new_window_shows_once_what_an_import_brought_while_no_window_was_open() {
    let server = Server::default();
    server.start();
    server.end(JobState::Done);

    let mut state = window();
    let applied = look(&mut state, &server);

    assert!(applied.changed);
    let done = state.import_done().expect("the notice of the import");
    assert_eq!(done.headline, "Imported 7 books into Home.");
    assert_eq!(done.problems.as_deref(), Some("1 book had problems."));
    state.close_import_done();
    look(&mut state, &server);
    assert_eq!(state.import_done(), None);

    let mut next = window();
    look(&mut next, &server);
    assert_eq!(next.import_done(), None);
}

#[test]
fn a_new_window_says_once_that_an_import_failed_while_no_window_was_open() {
    let server = Server::default();
    server.start();
    server.end(JobState::Failed);

    let mut state = window();
    assert!(look(&mut state, &server).toast);
    assert!(state.notices.is_error);

    assert!(!look(&mut window(), &server).toast);
}

#[test]
fn a_new_window_says_that_an_import_did_not_go_on_after_a_restart_of_the_server() {
    let server = Server::default();
    server.start();
    let mut failed = Job::running(JobId(8), JobKind::Import, &home(), 0);
    failed.end(JobState::Failed, Some("The disk is full.".into()));
    *server.jobs.lock().unwrap() = vec![failed];

    assert!(look(&mut window(), &server).toast);
}

#[test]
fn the_notice_waits_for_the_name_of_the_library() {
    let server = Server::default();
    server.start();
    server.end(JobState::Done);
    let mut state = ViewState::default();
    look(&mut state, &server);

    state.library.libraries = vec![info("home", "Home")];
    state.library.current = Some(home());
    look(&mut state, &server);

    assert_eq!(
        state.import_done().map(|done| done.headline.as_str()),
        Some("Imported 7 books into Home.")
    );
}

#[test]
fn a_new_window_says_nothing_of_an_ended_import_of_another_device() {
    let server = Server::default();
    server.start();
    server.end(JobState::Failed);
    server.unseen.lock().unwrap().clear();

    let mut state = window();
    assert!(!look(&mut state, &server).toast);
    assert_eq!(state.import_done(), None);
}
