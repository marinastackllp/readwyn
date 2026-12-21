use std::panic::{AssertUnwindSafe, catch_unwind};

use super::*;

fn library(name: &str) -> LibraryId {
    LibraryId(name.to_owned())
}

fn progress(done: u32, total: u32, step: AddStep) -> AddProgress {
    AddProgress { done, total, step }
}

#[test]
fn a_library_without_a_run_has_no_progress() {
    let runs = AddRuns::default();
    assert_eq!(runs.get(&library("main")), None);
}

#[test]
fn a_run_gives_its_progress_until_it_ends() {
    let runs = AddRuns::default();
    let main = library("main");
    let run = runs.start(&main, 12);
    assert_eq!(runs.get(&main), Some(progress(0, 12, AddStep::Reading)));
    run.report(progress(3, 12, AddStep::Converting));
    assert_eq!(runs.get(&main), Some(progress(3, 12, AddStep::Converting)));
    // The run of one library is no progress of another library.
    assert_eq!(runs.get(&library("other")), None);
    drop(run);
    assert_eq!(runs.get(&main), None);
}

#[test]
fn two_runs_in_one_library_add_up() {
    let runs = AddRuns::default();
    let main = library("main");
    let first = runs.start(&main, 12);
    let second = runs.start(&main, 3);
    first.report(progress(5, 12, AddStep::Reading));
    second.report(progress(1, 3, AddStep::Converting));
    assert_eq!(runs.get(&main), Some(progress(6, 15, AddStep::Converting)));
    // The end of a run removes its share only.
    drop(second);
    assert_eq!(runs.get(&main), Some(progress(5, 12, AddStep::Reading)));
    drop(first);
    assert_eq!(runs.get(&main), None);
}

#[test]
fn a_run_that_returns_early_leaves_no_share() {
    let runs = AddRuns::default();
    let main = library("main");
    let add = |fail: bool| -> Result<(), ()> {
        let run = runs.start(&main, 4);
        run.report(progress(1, 4, AddStep::Reading));
        if fail {
            return Err(());
        }
        run.report(progress(4, 4, AddStep::Reading));
        Ok(())
    };
    assert_eq!(add(true), Err(()));
    assert_eq!(runs.get(&main), None);
    assert_eq!(add(false), Ok(()));
    assert_eq!(runs.get(&main), None);
}

#[test]
fn a_run_that_panics_leaves_no_share() {
    let runs = AddRuns::default();
    let main = library("main");
    let other = runs.start(&main, 2);
    let panicked = catch_unwind(AssertUnwindSafe(|| {
        let run = runs.start(&main, 4);
        run.report(progress(1, 4, AddStep::Converting));
        panic!("a converter failed");
    }));
    assert!(panicked.is_err());
    assert_eq!(runs.get(&main), Some(progress(0, 2, AddStep::Reading)));
    drop(other);
    assert_eq!(runs.get(&main), None);
}
