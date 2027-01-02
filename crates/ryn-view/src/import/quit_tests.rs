use std::sync::Mutex;

use ryn_api::{ApiError, BookId, Computer, Connection, JobState, PartialBackend, Target};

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
    assert_eq!(state.ask_quit(Vec::new()), QuitStep::Ask);
    assert_eq!(state.quit.asked, [JobId(2)]);
    let (title, text) = state.quit_alert().expect("the alert shows");
    assert_eq!(title, "Stop the import from calibre and quit?");
    assert_eq!(
        text,
        "The import stops after the current book. The 412 books that arrived stay in \
         “Calibre Library”."
    );

    state.cancel_quit();
    assert_eq!(state.quit_alert(), None);
    assert!(!state.confirm_quit());

    assert_eq!(state.ask_quit(Vec::new()), QuitStep::Ask);
    assert!(state.confirm_quit());
    assert_eq!(state.quit_alert(), None);
    assert_eq!(state.ask_quit(Vec::new()), QuitStep::Wait);
    assert!(!state.quit_needs_jobs());
}

#[test]
fn a_quit_asks_about_each_import_that_runs_in_the_app() {
    let mut state = state_with(vec![
        import(1, JobState::Running),
        import(2, JobState::Running),
    ]);
    assert_eq!(state.ask_quit(Vec::new()), QuitStep::Ask);
    assert_eq!(state.quit.asked, [JobId(1), JobId(2)]);
    let (title, text) = state.quit_alert().expect("the alert shows");
    assert_eq!(title, "Stop the imports and quit?");
    assert_eq!(
        text,
        "Each import stops after its current book. The books that arrived stay in their \
         libraries."
    );
}

#[test]
fn a_restart_asks_while_an_import_runs_in_the_app() {
    let mut state = state_with(vec![import(2, JobState::Running)]);
    assert_eq!(state.ask_restart(Vec::new()), QuitStep::Ask);
    assert!(state.confirm_quit());
    assert!(state.quit.restart);

    assert_eq!(state.ask_quit(Vec::new()), QuitStep::Wait);
    assert!(!state.quit.restart);

    let mut state = state_with(vec![import(1, JobState::Stopped)]);
    assert_eq!(state.ask_restart(Vec::new()), QuitStep::Now);
}

#[test]
fn a_quit_without_an_import_of_the_app_quits_at_once() {
    let mut state = state_with(vec![import(1, JobState::Stopped)]);
    assert_eq!(state.ask_quit(Vec::new()), QuitStep::Now);

    let mut state = state_with(Vec::new());
    state.library.extras.jobs = vec![import(2, JobState::Running)];
    assert_eq!(state.ask_quit(Vec::new()), QuitStep::Now);
}

#[test]
fn a_quit_reads_the_jobs_again() {
    let mut state = state_with(vec![import(2, JobState::Running)]);
    assert!(state.quit_needs_jobs());
    assert_eq!(state.ask_quit(Vec::new()), QuitStep::Ask);
    let same = AppJobs::new(vec![import(2, JobState::Running)]);
    let applied = state.apply_jobs_found(jobs_for_quit(&same), false);
    assert!(!applied.changed);

    let ended = AppJobs::new(vec![import(2, JobState::Stopped)]);
    let applied = state.apply_jobs_found(jobs_for_quit(&ended), false);
    assert!(applied.changed, "the open alert draws again");
    assert_eq!(state.ask_quit(Vec::new()), QuitStep::Now);
    assert_eq!(state.quit_alert(), None);

    let applied = state.apply_jobs_found(jobs_for_quit(&same), false);
    assert!(!applied.changed, "no alert is open");
}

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
    assert_eq!(state.ask_quit(Vec::new()), QuitStep::Ask);
    let (_, text) = state.quit_alert().expect("the alert shows");
    assert!(text.ends_with("stay in “Calibre Library”."), "{text}");
}

fn lost(notes: u64, reviews: u64) -> Vec<WaitingNote> {
    let text = |book: u64, highlight: Option<String>| WaitingNote {
        computer: ryn_api::Computer::default(),
        library: LibraryId("home".into()),
        book: BookId(book),
        highlight,
        text: Some("typed".into()),
        replaces: Vec::new(),
        joined: Vec::new(),
    };
    let notes = (0..notes).map(|n| text(1, Some(format!("h{n}"))));
    notes.chain((0..reviews).map(|n| text(n, None))).collect()
}

#[test]
fn the_alert_names_the_typed_texts_that_the_quit_loses() {
    let cases = [
        ((1, 0), "note is", "it"),
        ((2, 0), "notes are", "them"),
        ((0, 1), "review is", "it"),
        ((0, 2), "reviews are", "them"),
        ((1, 1), "notes and reviews are", "them"),
    ];
    for ((notes, reviews), what, them) in cases {
        let mut state = state_with(Vec::new());
        assert_eq!(state.ask_about_lost(lost(notes, reviews)), QuitStep::Ask);
        let (title, text) = state.quit_alert().expect("the alert shows");
        assert_eq!(title, format!("Your {what} not saved."));
        assert_eq!(
            text,
            format!(
                "Readwyn can’t save {them} in the library or on this computer. If you quit now, \
                 the {what} lost."
            )
        );
        state.cancel_quit();
        assert_eq!(state.quit_alert(), None);
    }
}

#[test]
fn the_texts_of_the_reader_and_of_the_book_page_for_one_highlight_are_one_lost_note() {
    let mut state = state_with(Vec::new());
    state.ask_about_lost([lost(1, 0), lost(1, 0)].concat());
    let (title, _) = state.quit_alert().expect("the alert shows");
    assert_eq!(title, "Your note is not saved.");
}

struct AppJobs {
    jobs: Mutex<Vec<Job>>,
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

fn stop_and_quit(backend: &AppJobs) -> (ApiResult<()>, u32) {
    let waits = Mutex::new(0);
    let pause = |wait: Duration| {
        assert_eq!(wait, STOP_POLL);
        *waits.lock().unwrap() += 1;
        backend.end_one();
    };
    let result = stop_for_quit(backend, &LongTasks::default(), &[], &pause);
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

#[test]
fn stop_and_quit_waits_a_minute_at_most_for_an_import_that_does_not_end() {
    let backend = AppJobs::new(vec![import(1, JobState::Running)]);
    let waited = Mutex::new(Duration::ZERO);
    let pause = |wait: Duration| *waited.lock().unwrap() += wait;
    stop_for_quit(&backend, &LongTasks::default(), &[], &pause).unwrap();
    assert_eq!(*waited.lock().unwrap(), Duration::from_secs(60));
    assert_eq!(backend.running(), 1);
}

#[test]
fn a_quit_asks_while_a_long_task_runs_and_only_once() {
    let mut state = state_with(Vec::new());
    let tasks = LongTasks::default();
    let merge = tasks.during(LongTask::Merge, Computer::default(), |_| ());
    assert_eq!(state.ask_quit(state.tasks_to_ask(&tasks)), QuitStep::Ask);
    assert!(!state.quit.asks_only_about_imports());
    let (title, text) = state.quit_alert().expect("the alert shows");
    assert_eq!(title, "Stop the merge and quit?");
    assert_eq!(text, "If it is not complete, your books stay as they are.");

    assert!(state.confirm_quit());
    assert_eq!(state.quit_alert(), None);
    assert_eq!(state.tasks_to_ask(&tasks), [], "the quit asks twice");
    let count = tasks.during(LongTask::CountWords, Computer::default(), |_| ());
    let asked: Vec<LongTask> = state.tasks_to_ask(&tasks).iter().map(|t| t.task).collect();
    assert_eq!(asked, [LongTask::CountWords], "a new task has its question");

    state.cancel_quit();
    assert_eq!(
        state.tasks_to_ask(&tasks).len(),
        2,
        "a later quit asks again"
    );
    drop((merge, count));
    assert_eq!(state.tasks_to_ask(&tasks), []);
}

#[test]
fn one_question_is_about_an_import_and_the_tasks_beside_it() {
    let mut state = state_with(vec![import(1, JobState::Running)]);
    let tasks = LongTasks::default();
    let _sync = tasks.during(LongTask::SyncDevice, Computer::default(), |_| ());
    assert_eq!(state.ask_quit(state.tasks_to_ask(&tasks)), QuitStep::Ask);
    let (title, text) = state.quit_alert().expect("the alert shows");
    assert_eq!(title, "Stop these tasks and quit?");
    assert!(text.contains("keep it connected"), "{text}");
}

#[test]
fn a_quit_stops_a_search_for_details_that_runs_in_the_app() {
    let details = "Stop fetching book details and quit?";
    let covers = "Stop searching for covers and quit?";
    for (kind, asks) in [
        (JobKind::FetchDetails, details),
        (JobKind::FindCovers, covers),
    ] {
        let fetch = Job {
            kind,
            ..import(1, JobState::Running)
        };
        let mut state = state_with(vec![fetch.clone()]);
        assert_eq!(state.ask_quit(Vec::new()), QuitStep::Ask);
        let (title, text) = state.quit_alert().expect("the alert shows");
        assert_eq!(title, asks);
        assert_eq!(text, text!("window-quit-search-text"));
        let backend = AppJobs::new(vec![fetch]);
        stop_and_quit(&backend).0.unwrap();
        assert_eq!(*backend.stops.lock().unwrap(), [JobId(1)]);
    }
}

#[test]
fn a_quit_beside_a_background_server_leaves_a_task_of_the_library_to_it() {
    let mut state = state_with(Vec::new());
    let tasks = LongTasks::default();
    let _convert = tasks.during(LongTask::ConvertBooks, Computer::default(), |_| ());
    assert_eq!(state.tasks_to_ask(&tasks).len(), 1);
    state.server.status = Some(ryn_api::ServerStatus {
        background: true,
        ..Default::default()
    });
    assert_eq!(state.tasks_to_ask(&tasks), []);
}

/// A half-written device waits for its next connection.
#[test]
fn stop_and_quit_lets_a_sync_with_a_device_end_for_a_minute_at_most() {
    let tasks = LongTasks::default();
    let count = tasks.during(LongTask::CountWords, Computer::default(), |_| ());
    let sync = tasks.during(LongTask::SyncDevice, Computer::default(), |_| ());
    let ids: Vec<TaskId> = tasks.stopped_by_quit(true).iter().map(|t| t.id).collect();
    let stop = |stopped: &[TaskId], ends: Option<Box<dyn FnOnce()>>| {
        let (ends, waited) = (
            std::cell::RefCell::new(ends),
            std::cell::Cell::new(Duration::ZERO),
        );
        let pause = |wait: Duration| {
            waited.set(waited.get() + wait);
            if let Some(ends) = ends.take() {
                ends();
            }
        };
        stop_for_quit(&AppJobs::new(Vec::new()), &tasks, stopped, &pause).unwrap();
        waited.get()
    };
    assert_eq!(stop(&ids[..1], None), Duration::ZERO, "a count just ends");
    assert_eq!(stop(&ids, None), Duration::from_secs(60));
    assert_eq!(stop(&ids, Some(Box::new(move || drop(sync)))), STOP_POLL);
    drop(count);
}
