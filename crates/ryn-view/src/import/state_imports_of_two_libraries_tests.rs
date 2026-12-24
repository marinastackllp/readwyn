use ryn_api::{JobId, JobKind, JobState};

use super::tests::{found_jobs, info};
use super::*;

fn window_on(library: &str) -> ViewState {
    let mut state = ViewState::default();
    state.library.libraries = vec![info("home", "Home"), info("work", "Work")];
    state.library.current = Some(LibraryId(library.into()));
    state
}

fn import(id: u64, library: &str, state: JobState) -> Job {
    let mut job = Job::running(
        JobId(id),
        JobKind::Import,
        &LibraryId(library.into()),
        id as u32,
    );
    job.done = id as u32;
    job.state = state;
    job
}

fn headline_in(state: &mut ViewState, library: &str) -> Option<String> {
    state.library.current = Some(LibraryId(library.into()));
    state.import_done().map(|done| done.headline.clone())
}

#[test]
fn the_end_of_an_import_keeps_the_notice_of_the_other_library() {
    let mut state = window_on("work");
    state.library.extras.jobs = vec![
        import(1, "home", JobState::Running),
        import(2, "work", JobState::Running),
    ];
    let home_ended = import(1, "home", JobState::Done);
    state.apply_jobs_found(
        found_jobs(vec![
            home_ended.clone(),
            import(2, "work", JobState::Running),
        ]),
        false,
    );
    state.apply_jobs_found(
        found_jobs(vec![home_ended, import(2, "work", JobState::Done)]),
        false,
    );

    assert_eq!(
        headline_in(&mut state, "home").as_deref(),
        Some("Imported 1 book into Home.")
    );
    assert_eq!(
        headline_in(&mut state, "work").as_deref(),
        Some("Imported 2 books into Work.")
    );
}

#[test]
fn the_start_of_an_import_keeps_the_notice_of_the_other_library() {
    let mut state = window_on("home");
    for library in ["home", "work"] {
        state.library.extras.jobs = vec![import(1, library, JobState::Running)];
        state.apply_jobs_found(found_jobs(vec![import(1, library, JobState::Done)]), false);
    }

    state.apply_import_started(import(2, "work", JobState::Running));

    assert_eq!(headline_in(&mut state, "work"), None);
    assert_eq!(
        headline_in(&mut state, "home").as_deref(),
        Some("Imported 1 book into Home.")
    );
}
