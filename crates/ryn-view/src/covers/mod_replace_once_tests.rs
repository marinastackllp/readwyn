use ryn_api::ApiError;

use super::tests::{job, reviewing_run};
use super::*;

const RUN: JobId = JobId(1);

#[test]
fn a_second_replace_waits_for_the_reply_of_the_first() {
    let mut run = reviewing_run();
    assert!(run.begin_replace().is_some());
    assert_eq!(run.begin_replace(), None);
}

#[test]
fn replace_works_again_after_an_error() {
    let mut run = reviewing_run();
    let request = run.begin_replace();
    let error = ApiError::other("The disk is full.");
    assert_eq!(
        run.apply_replaced(RUN, Err(error.clone())),
        Err(error.clone())
    );
    assert_eq!(run, reviewing_run());
    assert_eq!(run.begin_replace(), request);
}

#[test]
fn the_reply_of_an_older_run_keeps_the_run_of_now() {
    let applied = AppliedFound {
        saved: 3,
        ..AppliedFound::default()
    };
    for reply in [Ok(applied), Err(ApiError::other("The disk is full."))] {
        let mut run = reviewing_run();
        run.begin_replace();
        run.apply_started(job(2, JobState::Running, None), &mut Vec::new());
        let now = run.clone();
        let applied = run.apply_replaced(RUN, reply.clone());
        assert_eq!(run, now);
        assert_eq!(
            applied.map(|then| then.toast),
            reply.map(|_| "Replaced 3 covers.".to_owned())
        );
    }
}
