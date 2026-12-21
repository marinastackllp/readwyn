//! The found covers of a run of "Find better covers" name the job of that run
//! (`docs/features.md`, row 24).

#[path = "../support/mod.rs"]
mod support;

use std::time::{Duration, Instant};

use ryn_api::calls::*;
use ryn_api::{BookId, Job, JobId, JobState};
use support::Env;

const DUNE: BookId = BookId(1);

fn finished(env: &Env, id: JobId) -> Job {
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        let job = env
            .core
            .jobs()
            .unwrap()
            .into_iter()
            .find(|j| j.id == id)
            .expect("the job is listed");
        if job.state != JobState::Running {
            return job;
        }
        assert!(Instant::now() < deadline, "the job did not finish: {job:?}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// Each run keeps the ID of its own job in what it found, so that the review applies
/// the covers of that run.
#[test]
fn mut_the_found_covers_name_the_job_of_their_run() {
    let env = Env::new();
    let lib = env.imported();
    env.core.set_cover_pace(Duration::ZERO);

    let first = env.core.start_find_covers(&lib, &[DUNE]).unwrap();
    finished(&env, first.id);
    let second = env.core.start_find_covers(&lib, &[DUNE]).unwrap();
    finished(&env, second.id);
    assert_ne!(first.id, second.id);

    assert_eq!(env.core.found_covers(first.id).unwrap().job, Some(first.id));
    assert_eq!(
        env.core.found_covers(second.id).unwrap().job,
        Some(second.id)
    );
}
