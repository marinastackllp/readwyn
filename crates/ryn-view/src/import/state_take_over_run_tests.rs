use ryn_api::health::FoundDetails;
use ryn_api::{FoundCovers, JobId, JobKind, JobState, Level, LinkState, Target};

use super::tests::{found_jobs, job};
use super::*;
use crate::covers::{CoversJobEnd, FindCovers};
use crate::health::fetch::{DetailsJob, FetchDetails};

fn calibre() -> LibraryId {
    LibraryId("calibre".into())
}

fn window() -> ViewState {
    let mut state = ViewState::default();
    state.library.current = Some(calibre());
    state
}

#[test]
fn a_new_window_shows_a_running_search_for_covers_and_waits_for_its_end() {
    let mut state = window();
    let running = job(4, JobKind::FindCovers, JobState::Running, 3);
    let applied = state.apply_jobs_found(found_jobs(vec![running.clone()]), false);
    assert!(applied.changed);
    let here = state.library.current.as_ref();
    assert_eq!(
        state
            .covers_here()
            .and_then(|run| run.running_in(&state.library.extras.jobs, here)),
        Some(&running)
    );

    let done = job(4, JobKind::FindCovers, JobState::Done, 10);
    let applied = state.apply_jobs_found(found_jobs(vec![done.clone()]), false);
    assert_eq!(applied.covers_finished, std::slice::from_ref(&done));
    assert_eq!(
        state
            .find_covers
            .get_mut(&calibre())
            .map(|run| run.apply_finished_job(done, &mut state.notices)),
        Some(CoversJobEnd::Ended(JobId(4)))
    );
}

#[test]
fn a_new_window_shows_a_running_fetch_of_details_and_waits_for_its_end() {
    let mut state = window();
    let running = job(4, JobKind::FetchDetails, JobState::Running, 3);
    let applied = state.apply_jobs_found(found_jobs(vec![running.clone()]), false);
    assert!(applied.changed);
    let here = state.library.current.as_ref();
    assert_eq!(
        state
            .details_here()
            .and_then(|run| run.running_in(&state.library.extras.jobs, here)),
        Some(&running)
    );

    let done = job(4, JobKind::FetchDetails, JobState::Done, 10);
    let applied = state.apply_jobs_found(found_jobs(vec![done.clone()]), false);
    assert_eq!(applied.details_finished, std::slice::from_ref(&done));
    assert_eq!(
        state.details_of(&calibre()).job_finished(done),
        DetailsJob::Finished
    );
}

#[test]
fn a_review_that_waits_stays_when_another_run_shows_up() {
    let mut state = window();
    let covers = FindCovers {
        job: Some(JobId(1)),
        found: Some(FoundCovers::default()),
        ..FindCovers::default()
    };
    let details = FetchDetails {
        job: Some(JobId(2)),
        found: Some(FoundDetails::default()),
        ..FetchDetails::default()
    };
    *state.covers_of(&calibre()) = covers.clone();
    *state.details_of(&calibre()) = details.clone();
    state.apply_jobs_found(
        found_jobs(vec![
            job(4, JobKind::FindCovers, JobState::Running, 0),
            job(5, JobKind::FetchDetails, JobState::Running, 0),
        ]),
        false,
    );
    assert_eq!(state.covers_here(), Some(&covers));
    assert_eq!(state.details_here(), Some(&details));
}

fn on_another_computer(state: &mut ViewState, level: Level) {
    let connection = &mut state.server.connection;
    connection.target = Target::AnotherMac {
        address: "192.168.1.20:7313".into(),
    };
    connection.state = LinkState::Connected;
    connection.level = Some(level);
}

#[test]
fn a_run_shows_only_to_a_user_who_may_review_it() {
    let running = [
        job(4, JobKind::FindCovers, JobState::Running, 0),
        job(5, JobKind::FetchDetails, JobState::Running, 0),
    ];
    let mut state = window();
    on_another_computer(&mut state, Level::Reading);
    state.apply_jobs_found(found_jobs(running.to_vec()), false);
    assert_eq!(state.covers_here(), None);
    assert_eq!(state.details_here(), None);

    on_another_computer(&mut state, Level::Admin);
    state.apply_jobs_found(found_jobs(running.to_vec()), false);
    assert_eq!(state.covers_of(&calibre()).job, Some(JobId(4)));
    assert_eq!(state.details_of(&calibre()).job, Some(JobId(5)));
}

#[test]
fn a_run_of_another_library_shows_although_this_library_waits_for_its_review() {
    let mut state = window();
    let waits = FetchDetails {
        job: Some(JobId(2)),
        found: Some(FoundDetails::default()),
        ..FetchDetails::default()
    };
    *state.details_of(&calibre()) = waits.clone();
    let mut running = job(5, JobKind::FetchDetails, JobState::Running, 0);
    running.library = LibraryId("kids".into());
    state.apply_jobs_found(found_jobs(vec![running.clone()]), false);
    assert_eq!(state.details_here(), Some(&waits));
    assert_eq!(state.details_of(&running.library).job, Some(JobId(5)));
}
