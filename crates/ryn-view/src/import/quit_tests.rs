use std::sync::Mutex;

use ryn_api::{ApiError, Connection, JobState, PartialBackend, Target};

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

fn library(id: &str, name: &str) -> LibraryInfo {
    LibraryInfo {
        id: LibraryId(id.into()),
        name: name.into(),
        data_folder: "/l".into(),
    }
}

/// The window of this Mac, and `jobs` in the process of the app.
fn state_with(jobs: Vec<Job>) -> ViewState {
    let mut state = ViewState::default();
    state.quit.jobs = jobs;
    state.library.libraries = vec![library("calibre", "Calibre Library")];
    state
}

#[test]
fn a_quit_asks_while_an_import_runs_in_the_app() {
    let mut state = state_with(vec![
        import(1, JobState::Done),
        import(2, JobState::Running),
    ]);
    assert_eq!(state.ask_quit(), QuitStep::Ask);
    assert_eq!(state.quit.asked, [JobId(2)]);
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
    assert!(!state.confirm_quit());

    // "Stop and Quit" stops the import, and a second quit waits for it.
    assert_eq!(state.ask_quit(), QuitStep::Ask);
    assert!(state.confirm_quit());
    assert_eq!(state.quit_alert(), None);
    assert_eq!(state.ask_quit(), QuitStep::Wait);
    assert!(!state.quit_needs_jobs());
}

#[test]
fn a_quit_asks_about_each_import_that_runs_in_the_app() {
    let mut state = state_with(vec![
        import(1, JobState::Running),
        import(2, JobState::Running),
    ]);
    assert_eq!(state.ask_quit(), QuitStep::Ask);
    assert_eq!(state.quit.asked, [JobId(1), JobId(2)]);
    let (title, text) = state.quit_alert().expect("the alert shows");
    assert_eq!(title, "Stop the imports and quit?");
    assert_eq!(
        text,
        "Each import stops after its current book. The books that arrived stay in their \
         libraries."
    );
}

/// A restart asks as a quit does. The last request decides what the app does after the stop.
#[test]
fn a_restart_asks_while_an_import_runs_in_the_app() {
    let mut state = state_with(vec![import(2, JobState::Running)]);
    assert_eq!(state.ask_restart(), QuitStep::Ask);
    assert!(state.confirm_quit());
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

    // The import that the window shows runs on another Mac or in the background server: it
    // goes on there.
    let mut state = state_with(Vec::new());
    state.library.extras.jobs = vec![import(2, JobState::Running)];
    assert_eq!(state.ask_quit(), QuitStep::Now);
}

/// The import ended while the window did not watch the jobs: the jobs of now decide, and the
/// alert of the earlier quit goes.
#[test]
fn a_quit_reads_the_jobs_again() {
    let mut state = state_with(vec![import(2, JobState::Running)]);
    assert!(state.quit_needs_jobs());
    assert_eq!(state.ask_quit(), QuitStep::Ask);

    let ended = AppJobs::new(vec![import(2, JobState::Stopped)]);
    state.apply_jobs_found(jobs_for_quit(&ended), false);
    assert_eq!(state.ask_quit(), QuitStep::Now);
    assert_eq!(state.quit_alert(), None);
}

/// The app shows the libraries of another Mac, whose job has the ID of the import in the app.
#[test]
fn a_quit_asks_about_the_import_of_this_mac_while_another_mac_shows() {
    let mut state = state_with(Vec::new());
    state.server.connection = Connection {
        target: Target::AnotherMac {
            address: "imac.local:4242".into(),
        },
        ..Connection::this_mac("iMac")
    };
    state.library.libraries = vec![library("other", "Library of the iMac")];
    let backend = AppJobs::new(vec![import(2, JobState::Running)]);
    state.apply_jobs_found(jobs_for_quit(&backend), false);
    assert_eq!(state.ask_quit(), QuitStep::Ask);
    let (_, text) = state.quit_alert().expect("the alert shows");
    assert!(text.ends_with("stay in “Calibre Library”."), "{text}");
}

/// A backend with jobs in the process of the app. The server that shows runs none.
struct AppJobs {
    jobs: Mutex<Vec<Job>>,
    /// The import that starts at the first stop.
    late: Mutex<Option<Job>>,
    stops: Mutex<Vec<JobId>>,
    refuses: Option<JobId>,
}

impl AppJobs {
    fn new(jobs: Vec<Job>) -> AppJobs {
        AppJobs {
            jobs: Mutex::new(jobs),
            late: Mutex::new(None),
            stops: Mutex::new(Vec::new()),
            refuses: None,
        }
    }

    /// Ends the first import that got its stop.
    fn end_one(&self) {
        let stops = self.stops.lock().unwrap();
        let mut jobs = self.jobs.lock().unwrap();
        if let Some(job) = (jobs.iter_mut())
            .filter(|job| self.refuses != Some(job.id))
            .find(|job| job.state == JobState::Running && stops.contains(&job.id))
        {
            job.state = JobState::Stopped;
        }
    }

    fn running(&self) -> usize {
        running_imports(&self.jobs.lock().unwrap()).count()
    }
}

impl PartialBackend for AppJobs {
    fn jobs(&self) -> ApiResult<Vec<Job>> {
        Ok(Vec::new())
    }

    fn app_jobs(&self) -> ApiResult<Vec<Job>> {
        Ok(self.jobs.lock().unwrap().clone())
    }

    fn this_mac_libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        Ok(vec![library("calibre", "Calibre Library")])
    }

    fn stop_job(&self, job: JobId) -> ApiResult<()> {
        self.stops.lock().unwrap().push(job);
        self.jobs
            .lock()
            .unwrap()
            .extend(self.late.lock().unwrap().take());
        if self.refuses == Some(job) {
            return Err(ApiError::other("no stop"));
        }
        Ok(())
    }
}

/// Runs "Stop and Quit" on `backend`: one import ends in each wait. Gives the number of waits.
fn stop_and_quit(backend: &AppJobs) -> (ApiResult<()>, u32) {
    let waits = Mutex::new(0);
    let pause = |wait: Duration| {
        assert_eq!(wait, STOP_POLL);
        *waits.lock().unwrap() += 1;
        backend.end_one();
    };
    let result = stop_imports_for_quit(backend, &pause);
    (result, waits.into_inner().unwrap())
}

#[test]
fn stop_and_quit_stops_each_import_and_waits_for_the_end_of_all() {
    let backend = AppJobs::new(vec![
        import(1, JobState::Running),
        import(2, JobState::Running),
    ]);
    let (result, waits) = stop_and_quit(&backend);
    result.unwrap();
    assert_eq!(*backend.stops.lock().unwrap(), [JobId(1), JobId(2)]);
    assert_eq!((backend.running(), waits), (0, 2));
}

#[test]
fn stop_and_quit_stops_an_import_that_started_since_the_alert() {
    let backend = AppJobs::new(vec![import(1, JobState::Running)]);
    *backend.late.lock().unwrap() = Some(import(2, JobState::Running));
    stop_and_quit(&backend).0.unwrap();
    assert_eq!(*backend.stops.lock().unwrap(), [JobId(1), JobId(2)]);
    assert_eq!(backend.running(), 0);
}

#[test]
fn a_stop_that_fails_is_the_error_after_the_stop_of_the_others() {
    let backend = AppJobs {
        refuses: Some(JobId(1)),
        ..AppJobs::new(vec![
            import(1, JobState::Running),
            import(2, JobState::Running),
        ])
    };
    let (result, waits) = stop_and_quit(&backend);
    assert!(result.is_err());
    assert_eq!(*backend.stops.lock().unwrap(), [JobId(1), JobId(2)]);
    assert_eq!((backend.running(), waits), (1, 1), "only the import 1 runs");
}
