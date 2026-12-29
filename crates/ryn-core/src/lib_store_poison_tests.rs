use std::panic::{AssertUnwindSafe, catch_unwind};

use ryn_api::calls::*;
use ryn_api::{ApiResult, ErrorKind, JobState, LibraryId};

use crate::Core;
use crate::test_support::{core, wait_until};

fn poison(core: &Core, library: &LibraryId) {
    let panicked = catch_unwind(AssertUnwindSafe(|| {
        core.with_store(library, |_| -> ApiResult<()> { panic!("a parser failed") })
    }));
    assert!(panicked.is_err());
}

#[test]
fn a_poisoned_library_gives_an_error_and_the_other_library_goes_on() {
    let dir = tempfile::tempdir().unwrap();
    let core = core(dir.path());
    let broken = core.create_library("Broken").unwrap().id;
    let other = core.create_library("Other").unwrap().id;
    poison(&core, &broken);

    let error = core.with_store(&broken, |_| Ok(())).unwrap_err();
    assert_eq!(error.kind, ErrorKind::Other);
    assert!(core.version(Some(&broken)).is_err());
    core.with_store(&other, |_| Ok(())).unwrap();
    assert!(core.libraries().unwrap().iter().any(|l| l.id == broken));

    core.close_all();
    core.with_store(&broken, |_| Ok(())).unwrap();
}

#[test]
fn a_poisoned_my_words_gives_an_error_until_the_stores_close() {
    let dir = tempfile::tempdir().unwrap();
    let core = core(dir.path());
    let panicked = catch_unwind(AssertUnwindSafe(|| {
        core.as_words()
            .with_words(|_| -> ApiResult<()> { panic!("a lookup failed") })
    }));
    assert!(panicked.is_err());

    let error = core.as_words().with_words(|_| Ok(())).unwrap_err();
    assert_eq!(error.kind, ErrorKind::Other);

    core.close_all();
    core.as_words().with_words(|_| Ok(())).unwrap();
}

#[test]
fn the_compaction_of_a_poisoned_library_fails_with_the_error() {
    let dir = tempfile::tempdir().unwrap();
    let core = core(dir.path());
    let library = core.create_library("Broken").unwrap().id;
    poison(&core, &library);

    let job = core.start_compact(&library).unwrap();
    let now = || {
        let jobs = core.jobs().unwrap();
        jobs.into_iter().find(|j| j.id == job.id).unwrap()
    };
    wait_until("the job ends", || now().state != JobState::Running);
    let finished = now();
    assert_eq!(finished.state, JobState::Failed);
    assert!(finished.message.is_some());
}
