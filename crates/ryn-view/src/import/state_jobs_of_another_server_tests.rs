use std::sync::Mutex;

use ryn_api::{Connection, JobId, JobKind, JobState, LinkState, PartialBackend, Target};

use super::tests::info;
use super::*;
use crate::covers::{CoversJobEnd, FindCovers};
use crate::health::fetch::{DetailsJob, FetchDetails};
use crate::import::actions;

struct Server {
    connection: Connection,
    jobs: Mutex<Vec<Job>>,
    unseen: Mutex<UnseenImports>,
}

impl PartialBackend for Server {
    fn connection(&self) -> ApiResult<Connection> {
        Ok(self.connection.clone())
    }

    fn jobs(&self) -> ApiResult<Vec<Job>> {
        Ok(self.jobs.lock().unwrap().clone())
    }

    fn unseen_imports(&self) -> ApiResult<UnseenImports> {
        Ok(self.unseen.lock().unwrap().clone())
    }
}

impl Server {
    fn end(&self, state: JobState) {
        for job in self.jobs.lock().unwrap().iter_mut() {
            job.done = 7;
            job.end(state, Some("The disk is full.".into()));
        }
    }
}

fn first_job(kind: JobKind, library: &str) -> Mutex<Vec<Job>> {
    let library = LibraryId(library.into());
    Mutex::new(vec![Job::running(JobId(1), kind, &library, 10)])
}

fn unseen() -> UnseenImports {
    [(LibraryId("home".into()), JobId(1))].into()
}

fn this_mac(kind: JobKind) -> Server {
    Server {
        connection: Connection::this_mac("This Mac"),
        jobs: first_job(kind, "home"),
        unseen: Mutex::new(unseen()),
    }
}

fn another_mac(kind: JobKind) -> Server {
    Server {
        connection: Connection {
            target: Target::AnotherMac {
                address: "192.168.1.20:7313".into(),
            },
            state: LinkState::Connected,
            name: "Sid’s iMac".into(),
            ..Connection::default()
        },
        jobs: first_job(kind, "kids"),
        unseen: Mutex::new(unseen()),
    }
}

fn window(server: &Server) -> ViewState {
    let mut state = ViewState::default();
    state.apply_new_connection(server.connection.clone());
    state.library.libraries = vec![info("home", "Home"), info("kids", "Kids")];
    state.library.current = Some(LibraryId("home".into()));
    state
}

fn look(state: &mut ViewState, server: &Server) -> JobsApplied {
    let found = actions::poll_jobs(server, state.jobs_request());
    state.apply_jobs_found(found, false)
}

fn says_nothing(state: &ViewState, applied: &JobsApplied) {
    assert!(!applied.toast, "{:?}", state.toast());
    assert_eq!(state.toast(), None);
    assert_eq!(applied.imports_seen, []);
    assert!(state.library.extras.imports_done.is_empty());
}

#[test]
fn an_import_that_ended_on_another_server_before_the_switch_says_nothing() {
    for end in [JobState::Failed, JobState::Done] {
        for with_its_libraries in [false, true] {
            let (here, there) = (this_mac(JobKind::Import), another_mac(JobKind::Import));
            there.end(end);
            let mut state = window(&here);
            look(&mut state, &here);
            let connection = there.connection.clone();
            if with_its_libraries {
                state.apply_connection(connection);
            } else {
                state.apply_new_connection(connection);
            }
            let applied = look(&mut state, &there);
            says_nothing(&state, &applied);
        }
    }
}

#[test]
fn a_look_at_the_jobs_during_the_switch_says_nothing() {
    let (here, there) = (this_mac(JobKind::Import), another_mac(JobKind::Import));
    there.end(JobState::Failed);
    let mut state = window(&here);
    look(&mut state, &here);
    let applied = look(&mut state, &there);
    says_nothing(&state, &applied);

    let late = actions::poll_jobs(&here, state.jobs_request());
    state.apply_new_connection(there.connection.clone());
    state.apply_jobs_found(late, false);
    let applied = look(&mut state, &there);
    says_nothing(&state, &applied);
}

#[test]
fn an_import_that_ended_while_another_server_showed_says_its_end_after_the_switch_back() {
    for began_before_the_switch in [true, false] {
        let (here, there) = (this_mac(JobKind::Import), another_mac(JobKind::Import));
        let import = std::mem::take(&mut *here.jobs.lock().unwrap());
        here.unseen.lock().unwrap().clear();
        let begin = || {
            *here.jobs.lock().unwrap() = import.clone();
            *here.unseen.lock().unwrap() = unseen();
        };
        if began_before_the_switch {
            begin();
        }
        let mut state = window(&here);
        look(&mut state, &here);
        state.apply_new_connection(there.connection.clone());
        look(&mut state, &there);
        begin();
        here.end(JobState::Done);
        state.library.libraries = vec![info("kids", "Kids")];
        state.apply_new_connection(here.connection.clone());
        look(&mut state, &here);
        assert_eq!(state.import_done(), None, "the name is not known");

        state.library.libraries = vec![info("home", "Home")];
        look(&mut state, &here);
        let done = state.import_done().map(|done| done.headline.as_str());
        assert_eq!(
            done,
            Some("Imported 7 books into Home."),
            "began before the switch: {began_before_the_switch}"
        );
    }
}

#[test]
fn a_search_of_another_server_does_not_end_the_search_with_the_same_id() {
    for kind in [JobKind::FindCovers, JobKind::FetchDetails] {
        let (here, there) = (this_mac(kind), another_mac(kind));
        let mut state = window(&here);
        let own = here.jobs.lock().unwrap()[0].clone();
        *state.covers_of(&own.library) = FindCovers::started(&own);
        *state.details_of(&own.library) = FetchDetails::started(&own);
        look(&mut state, &here);
        state.apply_new_connection(there.connection.clone());
        look(&mut state, &there);
        there.end(JobState::Failed);

        let applied = look(&mut state, &there);
        for job in applied.covers_finished {
            let run = state.find_covers.get_mut(&own.library).expect("a run");
            let end = run.apply_finished_job(job, &mut state.notices);
            assert_eq!(end, CoversJobEnd::Other);
        }
        for job in applied.details_finished {
            assert_eq!(
                state.details_of(&own.library).job_finished(job),
                DetailsJob::Other
            );
        }
        assert_eq!(state.toast(), None);
    }
}
