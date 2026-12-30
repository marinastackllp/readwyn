use std::sync::Arc;

use super::*;
use crate::support::{TestAddHost, no_spine, three_files};

fn progress(done: u32, total: u32, step: AddStep) -> AddProgress {
    AddProgress { done, total, step }
}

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
        &mut |_| {},
        &mut |progress| seen.push(progress),
    );
    assert_eq!(
        seen,
        [
            progress(0, 3, AddStep::Reading),
            progress(1, 3, AddStep::Reading),
            progress(1, 3, AddStep::Converting),
            progress(1, 3, AddStep::Reading),
            progress(2, 3, AddStep::Reading),
            progress(3, 3, AddStep::Reading),
        ]
    );
    assert!(reviews.is_empty());
    assert_eq!(report.added.len(), 2, "{:?}", report.failed);
    assert_eq!(report.failed.len(), 1);
    assert_eq!(report.failed[0].0, files[2].0);
}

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
    assert_eq!(host.fields.add_progress(&library), None);
}
