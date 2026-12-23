use std::sync::Mutex;

use ryn_api::{ApiError, Connection, LibraryId, LibraryInfo, PartialBackend, ServerStatus, Target};

use super::*;

fn import(id: u64, state: JobState) -> Job {
    Job {
        id: JobId(id),
        kind: JobKind::Import,
        library: LibraryId("calibre".into()),
        state,
        done: 412,
        total: 1206,
        percent: 34,
        current: None,
        step: None,
        seconds_left: None,
        message: None,
        warnings: Vec::new(),
        problem_books: 0,
        device: None,
    }
}

/// The window of this Mac with the server in the app, and `jobs`.
fn state_with(jobs: Vec<Job>) -> ViewState {
    let mut state = ViewState::default();
    state.library.extras.jobs = jobs;
    state.library.libraries = vec![LibraryInfo {
        id: LibraryId("calibre".into()),
        name: "Calibre Library".into(),
        data_folder: "/l".into(),
    }];
    state.server.status = Some(ServerStatus::default());
    state
}

#[test]
fn a_quit_asks_while_an_import_runs_in_the_app() {
    let mut state = state_with(vec![
        import(1, JobState::Done),
        import(2, JobState::Running),
    ]);
    assert_eq!(state.ask_quit(), QuitStep::Ask);
    assert_eq!(state.quit.asked, Some(JobId(2)));
    let (title, text) = state.quit_alert().expect("the alert shows");
    assert_eq!(title, "Stop the import from calibre and quit?");
    assert_eq!(
        text,
        "The import stops after the current book. The 412 books that arrived stay in \
         “Calibre Library”."
    );

    // "Keep importing" closes the alert.
    state.cancel_quit();
    assert_eq!(state.quit_alert(), None);

    // "Stop and Quit" gives the import to stop, and a second quit waits for it.
    assert_eq!(state.ask_quit(), QuitStep::Ask);
    assert_eq!(state.confirm_quit(), Some(JobId(2)));
    assert_eq!(state.quit_alert(), None);
    assert_eq!(state.ask_quit(), QuitStep::Wait);
}

/// A restart asks as a quit does. The last request decides what the app does after the stop.
#[test]
fn a_restart_asks_while_an_import_runs_in_the_app() {
    let mut state = state_with(vec![import(2, JobState::Running)]);
    assert_eq!(state.ask_restart(), QuitStep::Ask);
    assert_eq!(state.confirm_quit(), Some(JobId(2)));
    assert!(state.quit.restart);

    // A quit while the import stops: the app does not start again.
    assert_eq!(state.ask_quit(), QuitStep::Wait);
    assert!(!state.quit.restart);

    let mut state = state_with(vec![import(1, JobState::Stopped)]);
    assert_eq!(state.ask_restart(), QuitStep::Now);
}

#[test]
fn a_quit_without_an_import_of_the_app_quits_at_once() {
    // No import runs.
    let mut state = state_with(vec![import(1, JobState::Stopped)]);
    assert_eq!(state.ask_quit(), QuitStep::Now);

    // The background server keeps its import when the app quits.
    let mut state = state_with(vec![import(2, JobState::Running)]);
    state.server.status = Some(ServerStatus {
        background: true,
        ..ServerStatus::default()
    });
    assert_eq!(state.ask_quit(), QuitStep::Now);

    // The import of another Mac runs on that Mac.
    let mut state = state_with(vec![import(2, JobState::Running)]);
    state.server.connection = Connection {
        target: Target::AnotherMac {
            address: "imac.local:4242".into(),
        },
        ..Connection::this_mac("iMac")
    };
    assert_eq!(state.ask_quit(), QuitStep::Now);
}

/// The import ended while the window did not watch the jobs: the jobs of now decide, and the
/// alert of the earlier quit goes.
#[test]
fn a_quit_reads_the_jobs_again() {
    let mut state = state_with(vec![import(2, JobState::Running)]);
    assert!(state.quit_needs_jobs());
    assert_eq!(state.ask_quit(), QuitStep::Ask);

    let ended = Stopping {
        stopped: Mutex::new(Vec::new()),
        looks: Mutex::new(1),
    };
    state.apply_jobs_found(jobs_for_quit(&ended), false);
    assert_eq!(state.ask_quit(), QuitStep::Now);
    assert_eq!(state.quit.asked, None);

    // "Stop and Quit" waits already, and the background server keeps its import.
    state.quit.stopping = true;
    assert!(!state.quit_needs_jobs());
    state.quit.stopping = false;
    state.server.status = Some(ServerStatus {
        background: true,
        ..ServerStatus::default()
    });
    assert!(!state.quit_needs_jobs());
}

/// A backend whose import ends after the second look at the jobs.
struct Stopping {
    stopped: Mutex<Vec<JobId>>,
    looks: Mutex<u32>,
}

impl PartialBackend for Stopping {
    fn stop_job(&self, job: JobId) -> ApiResult<()> {
        self.stopped.lock().unwrap().push(job);
        Ok(())
    }

    fn jobs(&self) -> ApiResult<Vec<Job>> {
        let mut looks = self.looks.lock().unwrap();
        *looks += 1;
        let state = if *looks < 2 {
            JobState::Running
        } else {
            JobState::Stopped
        };
        Ok(vec![import(2, state)])
    }
}

#[test]
fn stop_and_quit_stops_the_import_and_waits_for_its_end() {
    let backend = Stopping {
        stopped: Mutex::new(Vec::new()),
        looks: Mutex::new(0),
    };
    let pauses = Mutex::new(0);
    let pause = |wait: std::time::Duration| {
        assert_eq!(wait, STOP_POLL);
        *pauses.lock().unwrap() += 1;
    };
    stop_import_for_quit(&backend, JobId(2), &pause).unwrap();
    assert_eq!(*backend.stopped.lock().unwrap(), [JobId(2)]);
    assert_eq!(*backend.looks.lock().unwrap(), 2);
    assert_eq!(*pauses.lock().unwrap(), 1);
}

/// A backend that refuses the stop.
struct Refusing;

impl PartialBackend for Refusing {
    fn stop_job(&self, _job: JobId) -> ApiResult<()> {
        Err(ApiError::not_found("no such job"))
    }
}

#[test]
fn a_stop_that_fails_is_the_error() {
    assert!(stop_import_for_quit(&Refusing, JobId(2), &|_| {}).is_err());
}
