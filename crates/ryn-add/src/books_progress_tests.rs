//! "Add books" reports its progress for each file (`BookCalls::add_progress`): the count
//! and the meter of its toast.

use std::sync::Arc;

use super::*;
use crate::support::{TestAddHost, no_spine, three_files};

fn progress(done: u32, total: u32, step: AddStep) -> AddProgress {
    AddProgress { done, total, step }
}

/// Completion check 2 of the group: the import reports progress for each file. Each file
/// is done whatever its result, a file that fails too. The MOBI book reports the step
/// Converting while it converts.
#[test]
fn add_reports_progress_for_each_file() {
    let home = tempfile::tempdir().unwrap();
    let mut store = Store::open(
        &home.path().join("data"),
        &home.path().join("index.db"),
        Arc::new(ryn_store::SystemClock),
        "me",
    )
    .unwrap();
    let files = three_files(&home.path().join("files"));
    let mut seen = Vec::new();
    let (report, reviews) = add_files_for(
        &mut store,
        &files,
        &[],
        no_spine,
        &mut |_, _| {},
        &mut |progress| seen.push(progress),
    );
    assert_eq!(
        seen,
        [
            progress(0, 3, AddStep::Reading),
            // The EPUB.
            progress(1, 3, AddStep::Reading),
            // The MOBI book converts.
            progress(1, 3, AddStep::Converting),
            progress(1, 3, AddStep::Reading),
            progress(2, 3, AddStep::Reading),
            // The file that is no book fails, and is done too.
            progress(3, 3, AddStep::Reading),
        ]
    );
    assert!(reviews.is_empty());
    assert_eq!(report.added.len(), 2, "{:?}", report.failed);
    assert_eq!(report.failed.len(), 1);
    assert_eq!(report.failed[0].0, files[2].0);
}

/// The record of the progress (`AddFields::add_progress`) gives `None` while no run goes on,
/// and the progress of the run while it goes on. The test of `ryn-core`
/// `the_core_gives_the_progress_of_a_run_while_it_goes_on` reads the same record through
/// `BookCalls::add_progress` of `Core`.
#[test]
fn the_record_gives_the_progress_of_a_run_while_it_goes_on() {
    let home = tempfile::tempdir().unwrap();
    let host = TestAddHost::new();
    let library = host.host.add_library("main");
    let add: &dyn AddHost = &host;
    assert_eq!(host.fields.add_progress(&library), None);
    let files = three_files(&home.path().join("files"));
    let mut inside = Vec::new();
    let (report, _) = add
        .add_book_files_seen(&library, &files, &mut |progress| {
            inside.push((progress, host.fields.add_progress(&library)));
        })
        .unwrap();
    assert_eq!(report.failed.len(), 1);
    // The record has each progress of the run when the run reports it.
    assert!(!inside.is_empty());
    for (progress, record) in &inside {
        assert_eq!(progress.total, 3);
        assert_eq!(*record, Some(*progress));
    }
    assert_eq!(inside.last().map(|(progress, _)| progress.done), Some(3));
    assert!(
        inside
            .iter()
            .any(|(progress, _)| progress.step == AddStep::Converting)
    );
    // The run ended: its share left the record.
    assert_eq!(host.fields.add_progress(&library), None);
}
