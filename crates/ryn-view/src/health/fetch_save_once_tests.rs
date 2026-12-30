use ryn_api::ApiError;

use super::failed_run_tests::{RUN, found, run};
use super::*;

fn reviewing_run() -> FetchDetails {
    FetchDetails {
        found: Some(found()),
        reviewing: true,
        ..run()
    }
}

#[test]
fn a_second_save_waits_for_the_reply_of_the_first() {
    let mut run = reviewing_run();
    assert!(run.begin_save().is_some());
    assert_eq!(run.begin_save(), None);
}

#[test]
fn save_works_again_after_an_error() {
    let mut run = reviewing_run();
    let request = run.begin_save();
    let error = ApiError::other("The disk is full.");
    assert_eq!(
        run.apply_saved_details(RUN, Err(error.clone())),
        Err(error.clone())
    );
    assert_eq!(run, reviewing_run());
    assert_eq!(run.begin_save(), request);
}

#[test]
fn the_reply_of_an_older_run_keeps_the_run_of_now() {
    let applied = AppliedFound {
        saved: 1,
        ..AppliedFound::default()
    };
    for reply in [Ok(applied), Err(ApiError::other("The disk is full."))] {
        let now = FetchDetails {
            job: Some(JobId(2)),
            ..run()
        };
        let mut run = now.clone();
        let applied = run.apply_saved_details(RUN, reply.clone());
        assert_eq!(run, now);
        assert_eq!(
            applied.map(|then| then.toast),
            reply.map(|_| "Saved 1 detail.".to_owned())
        );
    }
}
